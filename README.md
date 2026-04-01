# Lexin

**Lexin** is a statically-typed, C-superset language that compiles to C99.  
It extends C syntax with classes, generics, closures, and pattern matching, while keeping manual memory management and transparent C interoperability.

```
source.lx  →  Lexin compiler  →  output.c  →  cc  →  binary
```

---

## Table of Contents

1. [Installation](#installation)
2. [CLI Usage](#cli-usage)
3. [Language Syntax](#language-syntax)
   - [Primitive Types](#primitive-types)
   - [Variables](#variables)
   - [Operators](#operators)
   - [Functions](#functions)
   - [Generics](#generics)
   - [Control Flow](#control-flow)
   - [Pattern Matching](#pattern-matching)
   - [Structs](#structs)
   - [Classes & Inheritance](#classes--inheritance)
   - [Closures](#closures)
   - [Pointers & Memory](#pointers--memory)
   - [Arrays](#arrays)
4. [Type System](#type-system)
5. [C Interoperability](#c-interoperability)
6. [Runtime Library](#runtime-library)
7. [Compiler Internals](#compiler-internals)

---

## Installation

**Build from source (requires Rust + Cargo):**

```bash
git clone <repo>
cd lexin-compiler
cargo build --release
```

**Install the `lexin` binary globally:**

```bash
cargo install --path .
```

---

## CLI Usage

```
lexin <COMMAND> [OPTIONS] <INPUT>
```

### Commands

| Command | Description |
|---|---|
| `build <file.lx>` | Compile to C (produces `file.c`) |
| `check <file.lx>` | Type-check only, no output |
| `lex   <file.lx>` | Print the token stream |

### Build Options

| Flag | Description |
|---|---|
| `-o <path>` | Set output `.c` file path |
| `--compile` | Also invoke `cc` to produce a binary |
| `--emit-ast` | Print the parsed AST to stderr |
| `--emit-c` | (default) only emit the C file |

### Examples

```bash
# Type-check only
lexin check hello.lx

# Compile to C
lexin build hello.lx

# Compile to C and then to a binary
lexin build hello.lx --compile
./hello

# Custom output path
lexin build hello.lx -o out/hello_generated.c

# Debug: see token stream
lexin lex hello.lx

# Debug: see AST
lexin build hello.lx --emit-ast
```

### Compiling the emitted C manually

If you want to invoke `cc` yourself:

```bash
lexin build hello.lx
cc -std=c99 -I/path/to/lexin-compiler/runtime hello.c -o hello
./hello
```

---

## Language Syntax

### Primitive Types

| Lexin type | C equivalent | Description |
|---|---|---|
| `int` | `int` | Integer (32-bit signed) |
| `float` | `double` | Floating-point number |
| `bool` | `int` | Boolean (`true` / `false`) |
| `char` | `char` | Single character |
| `string` | `LxStr` | Immutable string (data + length) |
| `void` | `void` | No value |
| `*T` | `T*` | Pointer to T |

---

### Variables

Variables are declared with their type first, like C:

```c
int   x = 42;
float pi = 3.14159;
bool  flag = true;
char  c = 'A';
string greeting = "Hello, world!";
```

Declaration without initializer:

```c
int n;
```

---

### Operators

#### Arithmetic
```c
a + b    // add
a - b    // subtract
a * b    // multiply
a / b    // divide
a % b    // modulo
```

#### Comparison
```c
a == b   // equal
a != b   // not equal
a <  b   // less than
a <= b   // less than or equal
a >  b   // greater than
a >= b   // greater than or equal
```

#### Logical
```c
a && b   // logical AND
a || b   // logical OR
!a       // logical NOT
```

#### Bitwise
```c
a &  b   // bitwise AND
a |  b   // bitwise OR
a ^  b   // bitwise XOR
~a       // bitwise NOT
a << b   // left shift
a >> b   // right shift
```

#### Assignment
```c
x  = expr   // assign
x += expr   // add-assign
x -= expr   // subtract-assign
x *= expr   // multiply-assign
x /= expr   // divide-assign
```

#### Other
```c
a ? b : c   // ternary
&expr        // address-of
*expr        // dereference
(Type) expr  // cast
a .. b       // range (used in match)
```

---

### Functions

```c
fn name(type param1, type param2) -> returnType {
    // body
}
```

**Examples:**

```c
fn add(int a, int b) -> int {
    return a + b;
}

fn greet(string name) -> void {
    // use name
    return;
}

// No explicit return type defaults to void
fn setup(int x) -> void {
    return;
}
```

**Calling functions:**

```c
int result = add(10, 20);
greet("Alice");
```

---

### Generics

Functions and structs can be parameterized with generic type parameters using `<T>`.

**Generic function:**

```c
fn max<T>(T a, T b) -> T {
    return a > b ? a : b;
}
```

**Calling a generic function (explicit type):**

```c
int m = max::<int>(3, 7);
```

**Generic struct:**

```c
struct Pair<A, B> {
    A first;
    B second;
}
```

Generics are **monomorphized** — the compiler generates a separate concrete C function/struct for each unique set of type arguments. No runtime overhead.

---

### Control Flow

#### if / else

```c
if (condition) {
    // then
} else if (other) {
    // else if
} else {
    // else
}
```

#### while

```c
while (condition) {
    // body
}
```

#### for

```c
for (int i = 0; i < 10; i += 1) {
    // body
}
```

#### break / continue

```c
while (true) {
    if (done) break;
    if (skip) continue;
}
```

---

### Pattern Matching

`match` replaces chains of `if/else` and works on integers, ranges, strings, chars, booleans, structs, and wildcards.

```
match <expression> {
    <pattern> => <statement or block>,
    ...
}
```

**Integer patterns:**

```c
match n {
    0    => return "zero",
    1    => return "one",
    _    => return "many",
}
```

**Range patterns** (`lo..hi` means `lo <= n < hi`):

```c
match score {
    90..100 => return "A",
    80..90  => return "B",
    70..80  => return "C",
    _       => return "F",
}
```

**String patterns:**

```c
match name {
    "Alice" => return 1,
    "Bob"   => return 2,
    _       => return 0,
}
```

**Char patterns:**

```c
match ch {
    'a' => return 1,
    'b' => return 2,
    _   => return 0,
}
```

**Boolean patterns:**

```c
match flag {
    true  => return "yes",
    false => return "no",
}
```

**Null pattern:**

```c
match ptr {
    null => return "empty",
    _    => return "has value",
}
```

**Binding patterns** (bind the matched value to a name):

```c
match value {
    0 => return "zero",
    n => return "got something",   // n is bound to value
}
```

**Struct patterns:**

```c
match point {
    Point { x: 0, y: 0 } => return "origin",
    _                     => return "other",
}
```

**Wildcard `_`** matches anything and must be the last arm:

```c
match n {
    1 => return "one",
    _ => return "other",   // catch-all
}
```

---

### Structs

```c
struct Name {
    type fieldName;
    ...
}
```

**Define and use:**

```c
struct Point {
    int x;
    int y;
}

fn distance_sq(Point p) -> int {
    return p.x * p.x + p.y * p.y;
}

// Struct initialization
Point origin = Point { x: 0, y: 0 };
Point p      = Point { x: 3, y: 4 };

// Field access
int dsq = p.x * p.x + p.y * p.y;
```

**Generic struct:**

```c
struct Pair<A, B> {
    A first;
    B second;
}

Pair<int, float> p = Pair<int, float> { first: 1, second: 2.0 };
```

---

### Classes & Inheritance

Lexin supports single-inheritance OOP with virtual method dispatch.

#### Defining a class

```c
class ClassName {
    type field;

    fn methodName(self, type param) -> returnType {
        // body — access fields via self.field
    }

    virtual fn virtualMethod(self) -> returnType {
        // can be overridden by subclasses
    }
}
```

#### Inheritance

```c
class Base {
    int value;
    virtual fn describe(self) -> string {
        return "base";
    }
}

class Child extends Base {
    override fn describe(self) -> string {
        return "child";
    }
}
```

#### Creating instances

```c
Child c = new Child(/* constructor args */);
string s = c.describe();
```

#### Key rules

- Only **single inheritance** is supported.
- `virtual` marks a method as overridable.
- `override` marks a method as overriding a parent virtual method.
- `self` is always the first parameter of a method.
- Fields of the class are accessible as `self.fieldName`.
- Virtual dispatch compiles to a C **vtable** (struct of function pointers).

---

### Closures

Closures are anonymous functions that can be stored in variables and passed to other functions.

```c
fn(type param) -> returnType { body }
```

**Examples:**

```c
// Store in a variable
fn(int x) -> int adder = fn(int x) -> int { return x + 1; };

// Pass to a function
fn apply(fn(int) -> int f, int x) -> int {
    return f(x);
}

int result = apply(fn(int n) -> int { return n * 2; }, 5);
```

**Factory that returns a closure:**

```c
fn make_adder(int x) -> fn(int) -> int {
    return fn(int y) -> int {
        return x + y;
    };
}

fn(int) -> int add5 = make_adder(5);
```

> **Note:** Closures are heap-allocated (capture environment on the heap). You are responsible for freeing the closure's environment with `free`.

---

### Pointers & Memory

Lexin uses **manual memory management**. There is no garbage collector.

#### Pointer types

```c
*int ptr;          // pointer to int
*MyStruct p;       // pointer to struct
```

#### Address-of and dereference

```c
int x = 42;
*int p = &x;       // take address
int val = *p;      // dereference
```

#### Heap allocation — malloc

`malloc(Type)` allocates enough memory for one `Type` on the heap and returns `*Type`:

```c
*int p = malloc(int);
*p = 100;
```

#### Freeing memory

```c
free(p);           // as statement
```

Or as an expression:

```c
free(p);
```

> **Rule:** every `malloc` must have exactly one corresponding `free`. Lexin does **not** manage memory for you.

#### null

```c
*int p = null;

if (p == null) {
    // handle null
}
```

---

### Arrays

Arrays are declared as pointers and initialized with an array literal:

```c
int nums = { 1, 2, 3, 4, 5 };

// Index access
int first = nums[0];
nums[2] = 99;
```

---

## Type System

Lexin uses **static, nominal typing** with the following rules:

| Rule | Details |
|---|---|
| **Coercions** | `int ↔ char`, `int ↔ bool`, `int ↔ float` (widening) |
| **Null** | `null` is compatible with any pointer type `*T` |
| **Return types** | Must match the declared return type exactly (after coercions) |
| **Generics** | Type parameters are unconstrained; monomorphized at compile time |
| **No implicit casts** | Use explicit cast syntax `(Type) expr` otherwise |

**Explicit cast:**

```c
float f = 3.14;
int n = (int) f;

int x = 65;
char c = (char) x;   // 'A'
```

---

## C Interoperability

Since Lexin compiles directly to C99, interoperability is straightforward:

- The emitted `.c` file can be linked with any C library.
- Lexin strings (`string`) map to the `LxStr` struct. Pass `.data` and `.len` to C functions expecting `char*` / `size_t`.
- Lexin pointers (`*T`) are standard C pointers.
- You can call C functions from within Lexin code by declaring them as `fn` with the matching signature (they will be emitted as prototype declarations).

---

## Runtime Library

The file `runtime/lx_runtime.h` is automatically `#include`d in all generated C files. It provides:

| Symbol | Description |
|---|---|
| `LxStr` | String type: `{ const char* data; size_t len; }` |
| `LX_STR("literal")` | Construct an `LxStr` from a string literal |
| `lx_str_eq(a, b)` | Compare two `LxStr` values |
| `lx_str_concat(a, b)` | Concatenate two strings (heap-allocated result) |
| `lx_print_str(s)` | Print a string |
| `lx_println_str(s)` | Print a string with newline |
| `lx_print_int(n)` | Print an int |
| `lx_println_int(n)` | Print an int with newline |
| `lx_print_float(f)` | Print a float |
| `lx_println_float(f)` | Print a float with newline |
| `lx_malloc(size)` | Allocating memory (exits on OOM) |
| `lx_free(ptr)` | Free memory |
| `lx_realloc(ptr, size)` | Resize allocated memory |
| `LxClosure` | Closure type: `{ void* fn_ptr; void* env; }` |
| `lx_assert(cond)` | Assert a condition at runtime |
| `lx_panic(msg)` | Terminate with an error message |
| `lx_check_null(ptr)` | Terminate if pointer is null |

---

## Compiler Internals

The compiler is written in **Rust** and organized into these passes:

```
.lx source
   │
   ▼
Lexer (src/lexer/)
   Token stream with source positions
   │
   ▼
Parser (src/parser/)
   Abstract Syntax Tree (AST)
   │
   ▼
Resolver (src/semantic/scope.rs)
   Register all top-level declarations (functions, structs, classes)
   │
   ▼
Type Checker (src/semantic/type_checker.rs)
   Walk AST, verify types, report errors with source spans
   │
   ▼
Code Generator (src/codegen/emitter.rs)
   Emit C99: structs → C structs, classes → structs + vtables,
   generics → monomorphized copies, closures → env structs + trampolines,
   match → if/else or switch
   │
   ▼
.c output  →  cc  →  binary
```

### Project structure

```
lexin-compiler/
├── Cargo.toml
├── README.md
├── runtime/
│   └── lx_runtime.h          ← bundled C runtime header
├── src/
│   ├── main.rs               ← CLI (build / check / lex)
│   ├── lib.rs
│   ├── error/
│   │   └── diagnostic.rs     ← Span, Diagnostic, DiagnosticBag
│   ├── lexer/
│   │   ├── token.rs          ← Token enum
│   │   └── lexer.rs          ← Hand-written tokenizer
│   ├── parser/
│   │   ├── ast.rs            ← AST node types
│   │   └── parser.rs         ← Recursive descent + Pratt parser
│   ├── semantic/
│   │   ├── scope.rs          ← ScopeStack, GlobalSymbols
│   │   └── type_checker.rs   ← Resolver + TypeChecker
│   ├── types/
│   │   ├── ty.rs             ← Semantic Ty enum
│   │   └── mod.rs            ← resolve_type()
│   └── codegen/
│       └── emitter.rs        ← C code emitter
└── tests/
    └── integration/
        └── hello.lx          ← Example Lexin program
```
