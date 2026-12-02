#define _GNU_SOURCE
#include <execinfo.h>
#include <link.h>
#include <malloc.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

enum { trace_capacity = 4096, trace_depth = 20 };

struct event {
    size_t requested;
    size_t released;
    int depth;
    void *stack[trace_depth];
};

static _Thread_local struct event trace[trace_capacity];
static _Thread_local size_t count;
static _Thread_local bool active;

void puzzle_heap_trace_start(void) {
    void *warmup[2];
    backtrace(warmup, 2);
    count = 0;
    active = true;
}

static int image_base(struct dl_phdr_info *image, size_t size, void *result) {
    (void)size;
    if (*image->dlpi_name) return 0;
    *(uintptr_t *)result = image->dlpi_addr;
    return 1;
}

void puzzle_heap_trace_stop(void) {
    active = false;
    uintptr_t base = 0;
    if (!dl_iterate_phdr(image_base, &base)) return;
    for (size_t index = 0; index < count; ++index) {
        const struct event *event = &trace[index];
        fprintf(stderr, "HEAP %zu %zu", event->requested, event->released);
        for (int frame = 2; frame < event->depth; ++frame) {
            fprintf(stderr, " %zx", (size_t)((uintptr_t)event->stack[frame] - base - 1));
        }
        fputc('\n', stderr);
    }
}

static void record(size_t requested, size_t released) {
    if (!active || count == trace_capacity) return;
    active = false;
    struct event *entry = &trace[count++];
    entry->requested = requested;
    entry->released = released;
    entry->depth = backtrace(entry->stack, trace_depth);
    active = true;
}

void *__libc_malloc(size_t);
void *__libc_calloc(size_t, size_t);
void *__libc_realloc(void *, size_t);
void __libc_free(void *);

void *malloc(size_t size) {
    void *result = __libc_malloc(size);
    if (result) record(size, 0);
    return result;
}

void *calloc(size_t count, size_t size) {
    void *result = __libc_calloc(count, size);
    if (result) record(count * size, 0);
    return result;
}

void *realloc(void *ptr, size_t size) {
    size_t old = active && ptr ? malloc_usable_size(ptr) : 0;
    void *result = __libc_realloc(ptr, size);
    if (result) record(size, old);
    return result;
}

void free(void *ptr) {
    if (active && ptr) record(0, malloc_usable_size(ptr));
    __libc_free(ptr);
}
