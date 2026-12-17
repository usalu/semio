/* 🏠️ The stable host of the macOS fleet jobs: launchd starts this program, it starts the real job as its child and waits, so macOS holds the host responsible for every file access of the job and the consent given once to the host holds for all of them (and for every rebuild of the job). It forwards the stop signals, answers with the exit status of the job, and does nothing else.
 * Aufruf: SemioFleetHost Programm [Argument...] / usage: SemioFleetHost program [argument...]
 * See https://developer.apple.com/documentation/xcode/updating-mac-to-use-the-responsible-process */
#include <errno.h>
#include <signal.h>
#include <spawn.h>
#include <stdio.h>
#include <sys/wait.h>
#include <unistd.h>

extern char **environ;
static volatile pid_t job = 0;

static void forward(int number) { if (job > 0) kill(job, number); }

int main(int count, char **arguments) {
    if (count < 2) { fputs("usage: SemioFleetHost program [argument...] / Aufruf: SemioFleetHost Programm [Argument...]\n", stderr); return 64; }
    int signals[] = {SIGTERM, SIGINT, SIGHUP, SIGQUIT, SIGUSR1, SIGUSR2};
    for (unsigned index = 0; index < sizeof signals / sizeof *signals; index++) signal(signals[index], forward);
    pid_t started = 0;
    int failure = posix_spawn(&started, arguments[1], NULL, NULL, arguments + 1, environ);
    if (failure != 0) { fprintf(stderr, "SemioFleetHost: %s: error %d / Fehler %d\n", arguments[1], failure, failure); return 127; }
    job = started;
    int status = 0;
    while (waitpid(started, &status, 0) < 0) if (errno != EINTR) return 126;
    return WIFEXITED(status) ? WEXITSTATUS(status) : 128 + WTERMSIG(status);
}
