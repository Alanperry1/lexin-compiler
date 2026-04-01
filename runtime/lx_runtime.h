/*
 * lx_runtime.h — Lexin language runtime support header.
 * Include this in all Lexin-generated C files.
 */
#ifndef LX_RUNTIME_H
#define LX_RUNTIME_H

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stddef.h>

/* ── Memory management ──────────────────────────────────────────────── */

static inline void* lx_malloc(size_t size) {
    void* ptr = malloc(size);
    if (!ptr) { fprintf(stderr, "lexin: out of memory\n"); exit(1); }
    return ptr;
}

static inline void* lx_realloc(void* ptr, size_t size) {
    void* p = realloc(ptr, size);
    if (!p) { fprintf(stderr, "lexin: out of memory\n"); exit(1); }
    return p;
}

static inline void lx_free(void* ptr) {
    free(ptr);
}

/* ── String type ────────────────────────────────────────────────────── */

typedef struct {
    const char* data;
    size_t      len;
} LxStr;

/* Construct an LxStr from a string literal at compile time. */
#define LX_STR(literal) ((LxStr){ .data = (literal), .len = sizeof(literal) - 1 })

static inline int lx_str_eq(LxStr a, LxStr b) {
    return a.len == b.len && memcmp(a.data, b.data, a.len) == 0;
}

static inline int lx_str_eq_cstr(LxStr a, const char* b) {
    size_t blen = strlen(b);
    return a.len == blen && memcmp(a.data, b, blen) == 0;
}

static inline LxStr lx_str_concat(LxStr a, LxStr b) {
    size_t total = a.len + b.len;
    char* buf = (char*)lx_malloc(total + 1);
    memcpy(buf, a.data, a.len);
    memcpy(buf + a.len, b.data, b.len);
    buf[total] = '\0';
    return (LxStr){ .data = buf, .len = total };
}

static inline void lx_print_str(LxStr s) {
    fwrite(s.data, 1, s.len, stdout);
}

static inline void lx_println_str(LxStr s) {
    fwrite(s.data, 1, s.len, stdout);
    putchar('\n');
}

/* ── Closure type ───────────────────────────────────────────────────── */

typedef struct {
    void* fn_ptr;   /* pointer to the trampoline function */
    void* env;      /* heap-allocated capture environment */
} LxClosure;

/*
 * LX_CALL(closure, args...) — invoke a closure.
 * The trampoline signature is: RetTy fn(void* env, args...)
 * Cast fn_ptr to the appropriate function pointer type before calling.
 *
 * Usage: ((RetTy(*)(void*, ArgTy))(cl.fn_ptr))(cl.env, arg)
 */
#define LX_CALL(cl, fn_ptr_type, ...) \
    (((fn_ptr_type)(cl).fn_ptr)((cl).env, ##__VA_ARGS__))

/* ── print / println built-ins (simple overloads via _Generic) ─────── */

static inline void lx_print_int(int v)    { printf("%d", v); }
static inline void lx_print_float(double v){ printf("%g", v); }
static inline void lx_print_char(char c)  { putchar(c); }
static inline void lx_println_int(int v)  { printf("%d\n", v); }
static inline void lx_println_float(double v){ printf("%g\n", v); }
static inline void lx_println_char(char c){ printf("%c\n", c); }

/* ── assert / panic ────────────────────────────────────────────────── */

#define lx_assert(cond) \
    do { if (!(cond)) { fprintf(stderr, "lexin: assertion failed: %s\n", #cond); exit(1); } } while(0)

#define lx_panic(msg) \
    do { fprintf(stderr, "lexin: panic: %s\n", (msg)); exit(1); } while(0)

/* ── null check helper ─────────────────────────────────────────────── */
#define lx_check_null(ptr) \
    do { if ((ptr) == NULL) { fprintf(stderr, "lexin: null pointer dereference\n"); exit(1); } } while(0)

#endif /* LX_RUNTIME_H */
