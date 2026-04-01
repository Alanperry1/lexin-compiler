use std::path::PathBuf;
use clap::{Parser, Subcommand};
use lexin_compiler::{lexer, parser, semantic, codegen, error::DiagnosticBag};

/// The Lexin compiler — transpiles .lx source to C99.
#[derive(Parser)]
#[command(name = "lexin", version = "0.1.0", about = "The Lexin language compiler")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Compile a Lexin source file to C
    Build {
        /// Input Lexin source file (.lx)
        input: PathBuf,
        /// Output C file (default: same name with .c extension)
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Also emit the AST as debug output
        #[arg(long)]
        emit_ast: bool,
        /// Only emit C; do not invoke cc (default behaviour)
        #[arg(long)]
        emit_c: bool,
        /// Invoke cc to compile the emitted C to a binary
        #[arg(long)]
        compile: bool,
    },
    /// Type-check only (no output)
    Check {
        /// Input Lexin source file (.lx)
        input: PathBuf,
    },
    /// Lex only — print the token stream
    Lex {
        /// Input Lexin source file (.lx)
        input: PathBuf,
    },
}

fn read_source(path: &PathBuf) -> Result<String, String> {
    std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read '{}': {}", path.display(), e))
}

fn compile_phase(source: &str, file: &str, mut diagnostics: DiagnosticBag)
    -> Result<(parser::Program, semantic::GlobalSymbols, DiagnosticBag), DiagnosticBag>
{
    // Lexing
    let (tokens, lex_diag) = lexer::tokenize(source, file);
    for d in lex_diag.diagnostics { diagnostics.push(d); }
    if diagnostics.has_errors() { return Err(diagnostics); }

    // Parsing
    let (program, parse_diag) = parser::parse(tokens, file);
    for d in parse_diag.diagnostics { diagnostics.push(d); }
    if diagnostics.has_errors() { return Err(diagnostics); }

    // Semantic analysis
    let globals = semantic::analyze(&program, file, &mut diagnostics);
    if diagnostics.has_errors() { return Err(diagnostics); }

    Ok((program, globals, diagnostics))
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Lex { input } => {
            let src = match read_source(&input) { Ok(s) => s, Err(e) => { eprintln!("error: {}", e); std::process::exit(1); } };
            let file = input.display().to_string();
            let (tokens, diags) = lexer::tokenize(&src, &file);
            let lines: Vec<&str> = src.lines().collect();
            diags.emit_all(Some(&lines));
            for tok in &tokens {
                println!("{:>4}:{:<3} {:?}", tok.line, tok.col, tok.token);
            }
        }

        Commands::Check { input } => {
            let src = match read_source(&input) { Ok(s) => s, Err(e) => { eprintln!("error: {}", e); std::process::exit(1); } };
            let file = input.display().to_string();
            let diags = DiagnosticBag::new();
            let lines: Vec<&str> = src.lines().collect();
            match compile_phase(&src, &file, diags) {
                Ok((_, _, diags)) => {
                    diags.emit_all(Some(&lines));
                    println!("ok -- {} -- no errors", file);
                }
                Err(diags) => {
                    diags.emit_all(Some(&lines));
                    eprintln!("{} error(s)", diags.error_count());
                    std::process::exit(1);
                }
            }
        }

        Commands::Build { input, output, emit_ast, compile, .. } => {
            let src = match read_source(&input) { Ok(s) => s, Err(e) => { eprintln!("error: {}", e); std::process::exit(1); } };
            let file = input.display().to_string();
            let lines: Vec<&str> = src.lines().collect();
            let diags = DiagnosticBag::new();

            let (program, globals, diags) = match compile_phase(&src, &file, diags) {
                Ok(r) => r,
                Err(d) => {
                    d.emit_all(Some(&lines));
                    eprintln!("{} error(s)", d.error_count());
                    std::process::exit(1);
                }
            };
            diags.emit_all(Some(&lines));

            if emit_ast {
                eprintln!("=== AST ===");
                eprintln!("{:#?}", program);
            }

            // Code generation
            let c_code = codegen::emit(&program, &globals);

            // Determine output path
            let out_path = output.unwrap_or_else(|| input.with_extension("c"));
            if let Err(e) = std::fs::write(&out_path, &c_code) {
                eprintln!("error writing '{}': {}", out_path.display(), e);
                std::process::exit(1);
            }
            println!("written: {}", out_path.display());

            // Optionally invoke the C compiler
            if compile {
                let binary = out_path.with_extension("");
                let runtime_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("runtime");
                let status = std::process::Command::new("cc")
                    .arg("-std=c99")
                    .arg("-Wall")
                    .arg(format!("-I{}", runtime_dir.display()))
                    .arg(&out_path)
                    .arg("-o").arg(&binary)
                    .status();
                match status {
                    Ok(s) if s.success() => println!("binary: {}", binary.display()),
                    Ok(s) => { eprintln!("cc exited with {}", s); std::process::exit(1); }
                    Err(e) => { eprintln!("failed to invoke cc: {}", e); std::process::exit(1); }
                }
            }
        }
    }
}

