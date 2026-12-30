/* 🔬️ The counting oracle of the start-up budget: preloaded into one process, it writes one line `kind<tab>pid<tab>subject` per libc call that opens or lists a path, stats one, connects or starts a program. It sees libc entry points only: raw system calls and what a started program does itself are not seen. */
#define _GNU_SOURCE
#include <arpa/inet.h>
#include <dirent.h>
#include <dlfcn.h>
#include <fcntl.h>
#include <netinet/in.h>
#include <spawn.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/un.h>
#include <unistd.h>

#ifdef __APPLE__
#define WRAP(name) traced_##name
#define REAL(name) __typeof__(&name) real = &name
#else
#define WRAP(name) name
#define REAL(name) __typeof__(&name) real = (__typeof__(&name))dlsym(RTLD_NEXT, #name)
#endif

static __thread int nested;

static void note(const char *kind, const char *subject) {
    const char *file = getenv("SEMIO_TRACE_FILE");
    if (!file || !subject) return;
    char line[4200];
    int size = snprintf(line, sizeof line, "%s\t%d\t%s\n", kind, (int)getpid(), subject);
    if (size <= 0 || size >= (int)sizeof line) return;
#ifdef __APPLE__
    int out = open(file, O_WRONLY | O_APPEND | O_CREAT, 0600);
#else
    int out = ((int (*)(const char *, int, ...))dlsym(RTLD_NEXT, "open"))(file, O_WRONLY | O_APPEND | O_CREAT, 0600);
#endif
    if (out < 0) return;
    if (write(out, line, (size_t)size) < 0) {}
    close(out);
}

static void endpoint(const struct sockaddr *address) {
    char text[200], host[INET6_ADDRSTRLEN] = "";
    if (!address) return;
    if (address->sa_family == AF_INET) {
        const struct sockaddr_in *in = (const struct sockaddr_in *)address;
        inet_ntop(AF_INET, &in->sin_addr, host, sizeof host);
        snprintf(text, sizeof text, "%s:%d", host, ntohs(in->sin_port));
    } else if (address->sa_family == AF_INET6) {
        const struct sockaddr_in6 *in = (const struct sockaddr_in6 *)address;
        inet_ntop(AF_INET6, &in->sin6_addr, host, sizeof host);
        snprintf(text, sizeof text, "%s:%d", host, ntohs(in->sin6_port));
    } else if (address->sa_family == AF_UNIX) {
        snprintf(text, sizeof text, "unix:%s", ((const struct sockaddr_un *)address)->sun_path);
    } else return;
    note("connect", text);
}

#define MODE_OF(flags) mode_t mode = 0; if (flags & O_CREAT) { va_list list; va_start(list, flags); mode = (mode_t)va_arg(list, int); va_end(list); }

int WRAP(open)(const char *path, int flags, ...) {
    MODE_OF(flags)
    REAL(open);
    note("open", path);
    return real(path, flags, mode);
}

int WRAP(openat)(int directory, const char *path, int flags, ...) {
    MODE_OF(flags)
    REAL(openat);
    note("open", path);
    return real(directory, path, flags, mode);
}

DIR *WRAP(opendir)(const char *path) {
    REAL(opendir);
    note("open", path);
    return real(path);
}

int WRAP(stat)(const char *restrict path, struct stat *restrict found) {
    REAL(stat);
    note("stat", path);
    return real(path, found);
}

int WRAP(lstat)(const char *restrict path, struct stat *restrict found) {
    REAL(lstat);
    note("stat", path);
    return real(path, found);
}

#ifdef __GLIBC__
int connect(int socket, __CONST_SOCKADDR_ARG address, socklen_t size) {
    REAL(connect);
    endpoint(address.__sockaddr__);
#else
int WRAP(connect)(int socket, const struct sockaddr *address, socklen_t size) {
    REAL(connect);
    endpoint(address);
#endif
    return real(socket, address, size);
}

int WRAP(posix_spawn)(pid_t *child, const char *path, const posix_spawn_file_actions_t *actions, const posix_spawnattr_t *attributes, char *const arguments[], char *const environment[]) {
    REAL(posix_spawn);
    if (!nested++) note("spawn", path);
    int result = real(child, path, actions, attributes, arguments, environment);
    nested--;
    return result;
}

int WRAP(posix_spawnp)(pid_t *child, const char *path, const posix_spawn_file_actions_t *actions, const posix_spawnattr_t *attributes, char *const arguments[], char *const environment[]) {
    REAL(posix_spawnp);
    if (!nested++) note("spawn", path);
    int result = real(child, path, actions, attributes, arguments, environment);
    nested--;
    return result;
}

int WRAP(execve)(const char *path, char *const arguments[], char *const environment[]) {
    REAL(execve);
    if (!nested++) note("spawn", path);
    int result = real(path, arguments, environment);
    nested--;
    return result;
}

int WRAP(execvp)(const char *path, char *const arguments[]) {
    REAL(execvp);
    if (!nested++) note("spawn", path);
    int result = real(path, arguments);
    nested--;
    return result;
}

#ifdef __APPLE__
#define SWAP(name) { (const void *)traced_##name, (const void *)name }
__attribute__((used, section("__DATA,__interpose"))) static const struct { const void *mine, *theirs; } swaps[] = {
    SWAP(open), SWAP(openat), SWAP(opendir), SWAP(stat), SWAP(lstat), SWAP(connect), SWAP(posix_spawn), SWAP(posix_spawnp), SWAP(execve), SWAP(execvp),
};
#else
int statx(int directory, const char *restrict path, int flags, unsigned mask, struct statx *restrict found) {
    REAL(statx);
    note("stat", path);
    return real(directory, path, flags, mask, found);
}

int open64(const char *path, int flags, ...) { MODE_OF(flags) return open(path, flags, mode); }
int openat64(int directory, const char *path, int flags, ...) { MODE_OF(flags) return openat(directory, path, flags, mode); }
#endif
