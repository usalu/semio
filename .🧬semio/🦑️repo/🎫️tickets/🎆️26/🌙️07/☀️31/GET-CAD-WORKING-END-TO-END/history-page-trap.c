#include <mach-o/dyld.h>
#include <mach-o/loader.h>
#include <mach/arm/thread_status.h>
#include <signal.h>
#include <stdint.h>
#include <stdlib.h>
#include <sys/ucontext.h>
#include <unistd.h>
#include <unwind.h>

#ifdef CAD_HISTORY_TRAP_FIXTURE
__attribute__((noinline)) static void expose_failure(void) {
    __asm__ volatile ("add x0, x0, #0");
}

int main(void) {
    expose_failure();
    return 0;
}
#else
static uintptr_t slide;

static void emit_pc(uintptr_t pc) {
    char line[] = "CAD-HISTORY-FILE-PC 0x0000000000000000\n";
    const size_t start = sizeof("CAD-HISTORY-FILE-PC 0x") - 1;
    const char hex[] = "0123456789abcdef";
    for (size_t digit = 0; digit < 16; ++digit) {
        line[start + 15 - digit] = hex[pc & 15];
        pc >>= 4;
    }
    (void)write(STDERR_FILENO, line, sizeof(line) - 1);
}

static _Unwind_Reason_Code emit_frame(struct _Unwind_Context *context, void *count_pointer) {
    unsigned *count = count_pointer;
    if (*count == 28) {
        return _URC_END_OF_STACK;
    }
    (*count)++;
    emit_pc(_Unwind_GetIP(context) - slide);
    return _URC_NO_REASON;
}

static void report_trap(int signum, siginfo_t *signal_info, void *machine_context) {
    (void)signum;
    (void)signal_info;
    ucontext_t *context = machine_context;
    emit_pc(arm_thread_state64_get_pc(context->uc_mcontext->__ss) - slide);
    unsigned count = 0;
    _Unwind_Backtrace(emit_frame, &count);
    _Exit(77);
}

__attribute__((constructor)) static void listen_for_trap(void) {
    const struct mach_header *executable = NULL;
    for (uint32_t image = 0; image < _dyld_image_count(); ++image) {
        const struct mach_header *header = _dyld_get_image_header(image);
        if (header != NULL && header->filetype == MH_EXECUTE) {
            executable = header;
            slide = (uintptr_t)_dyld_get_image_vmaddr_slide(image);
            break;
        }
    }
    if (executable == NULL) {
        _Exit(78);
    }
    struct sigaction action = {0};
    action.sa_sigaction = report_trap;
    action.sa_flags = SA_SIGINFO;
    sigemptyset(&action.sa_mask);
    if (sigaction(SIGTRAP, &action, NULL) != 0) {
        _Exit(78);
    }
}
#endif
