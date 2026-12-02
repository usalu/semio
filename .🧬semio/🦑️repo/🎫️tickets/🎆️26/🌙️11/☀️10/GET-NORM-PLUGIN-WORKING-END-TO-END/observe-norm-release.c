#include <execinfo.h>
#include <malloc/malloc.h>
#include <stdlib.h>
#include <unistd.h>

static _Thread_local int recording;

static void observe_free(void *pointer) {
    if (pointer && !recording && malloc_size(pointer) == 6144) {
        recording = 1;
        void *frames[30];
        int count = backtrace(frames, 30);
        static const char message[] = "\n=== freed 6144-byte allocation ===\n";
        write(STDERR_FILENO, message, sizeof(message) - 1);
        backtrace_symbols_fd(frames, count, STDERR_FILENO);
        recording = 0;
    }
    free(pointer);
}

__attribute__((used, section("__DATA,__interpose")))
static const struct { void (*replacement)(void *); void (*original)(void *); } replacement = {
    observe_free, free
};
