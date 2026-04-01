/// A position in source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub file: String,
    pub line: usize,
    pub col: usize,
}

impl Span {
    pub fn new(file: impl Into<String>, line: usize, col: usize) -> Self {
        Span { file: file.into(), line, col }
    }
}

impl std::fmt::Display for Span {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}:{}", self.file, self.line, self.col)
    }
}

/// Severity of a diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Note,
}

/// A compiler diagnostic (error, warning, or note) with optional span.
#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub severity: Severity,
    pub span: Option<Span>,
    pub message: String,
    pub hint: Option<String>,
}

impl Diagnostic {
    pub fn error(span: Span, message: impl Into<String>) -> Self {
        Diagnostic { severity: Severity::Error, span: Some(span), message: message.into(), hint: None }
    }

    pub fn error_no_span(message: impl Into<String>) -> Self {
        Diagnostic { severity: Severity::Error, span: None, message: message.into(), hint: None }
    }

    pub fn warning(span: Span, message: impl Into<String>) -> Self {
        Diagnostic { severity: Severity::Warning, span: Some(span), message: message.into(), hint: None }
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Pretty-print this diagnostic to stderr.
    pub fn emit(&self, source_lines: Option<&[&str]>) {
        let prefix = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Note => "note",
        };
        if let Some(span) = &self.span {
            eprintln!("{}: {} [{}]", prefix, self.message, span);
            if let Some(lines) = source_lines {
                if span.line > 0 && span.line <= lines.len() {
                    let line_text = lines[span.line - 1];
                    eprintln!("  {:>4} | {}", span.line, line_text);
                    let arrow_pad = " ".repeat(span.col.saturating_sub(1));
                    eprintln!("       | {}^", arrow_pad);
                }
            }
        } else {
            eprintln!("{}: {}", prefix, self.message);
        }
        if let Some(hint) = &self.hint {
            eprintln!("  hint: {}", hint);
        }
    }
}

/// Accumulates diagnostics during compilation.
#[derive(Debug, Default)]
pub struct DiagnosticBag {
    pub diagnostics: Vec<Diagnostic>,
}

impl DiagnosticBag {
    pub fn new() -> Self {
        DiagnosticBag::default()
    }

    pub fn push(&mut self, d: Diagnostic) {
        self.diagnostics.push(d);
    }

    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(|d| d.severity == Severity::Error)
    }

    pub fn emit_all(&self, source_lines: Option<&[&str]>) {
        for d in &self.diagnostics {
            d.emit(source_lines);
        }
    }

    pub fn error_count(&self) -> usize {
        self.diagnostics.iter().filter(|d| d.severity == Severity::Error).count()
    }
}
