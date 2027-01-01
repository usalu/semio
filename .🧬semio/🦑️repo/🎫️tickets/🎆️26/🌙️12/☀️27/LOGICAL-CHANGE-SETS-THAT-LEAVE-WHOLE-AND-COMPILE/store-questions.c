/* 🧮️ Counts and slows down every question a trial program asks its scratch store. Loaded with DYLD_INSERT_LIBRARIES into our own trial programs only.
   TRIAL_STORE=<folder> TRIAL_COUNT=<file of 24 numbers of 8 bytes> TRIAL_MS=<wait before each open, stat, list or change> TRIAL_MBPS=<reading speed, 0 = free>
   TRIAL_LOG=<file>: one line a question: kind, tab, path, tab, the functions of the program that asked, innermost first.
   Numbers: class * 6 + kind; class 0 journals (/segments), 1 contents (/blobs/), 2 everything else; kind 0 open, 1 stat, 2 list, 3 change, 4 read calls, 5 bytes read; 18 waited ms. */
#include <dirent.h>
#include <dlfcn.h>
#include <execinfo.h>
#include <fcntl.h>
#include <stdarg.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/attr.h>
#include <sys/clonefile.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <unistd.h>
#include <copyfile.h>
static _Atomic unsigned long long *N; static char S[1024]; static size_t L; static int MS, MBPS, W = -1; static __thread int IN; static const void *ME; static signed char C[65536];
__attribute__((constructor)) static void begin(void) {
  const char *s = getenv("TRIAL_STORE"), *f = getenv("TRIAL_COUNT"), *m = getenv("TRIAL_MS"), *b = getenv("TRIAL_MBPS"); memset(C, -1, sizeof C);
  if (!s || !f) return; strlcpy(S, s, sizeof S); MS = m ? atoi(m) : 0; MBPS = b ? atoi(b) : 0;
  int d = open(f, O_RDWR | O_CREAT, 0644); if (d < 0) return; ftruncate(d, 192); void *p = mmap(0, 192, PROT_READ | PROT_WRITE, MAP_SHARED, d, 0); close(d); if (p != MAP_FAILED) { N = p; L = strlen(S); }
  const char *w = getenv("TRIAL_LOG"); if (w) { W = open(w, O_WRONLY | O_CREAT | O_APPEND, 0644); ME = dlsym(RTLD_MAIN_ONLY, "_mh_execute_header"); }
}
static int of(const char *p) { if (!N || !p || strncmp(p, S, L)) return -1; return strstr(p, "/segments") ? 0 : strstr(p, "/blobs/") ? 1 : 2; }
static int at(int d, const char *p) { if (p && p[0] == '/') return of(p); return d >= 0 && d < 65536 ? C[d] : -1; }
static void ask(int c, int k) { if (c < 0) return; N[c * 6 + k]++; if (MS) { usleep(MS * 1000); N[18] += MS; } }
static void tell(int c, int k, int d, const char *p) {
  if (W < 0 || c < 0 || IN) return; IN = 1; char b[4096], f[1024]; void *q[40]; int n = backtrace(q, 40), l, seen = 0;
  if (p && p[0] != '/' && d >= 0) { char g[1024]; if (fcntl(d, F_GETPATH, g) == 0) snprintf(f, sizeof f, "%s/%s", g, p); else snprintf(f, sizeof f, "?/%s", p); p = f; }
  else if (!p) { if (d < 0 || fcntl(d, F_GETPATH, f)) strcpy(f, "?"); p = f; }
  const char *t = strstr(p, "/v1"); l = snprintf(b, sizeof b, "%d\t%.900s\t", k, t ? t : p);
  for (int i = 2; i < n && seen < 14; i++) { Dl_info a; if (dladdr(q[i], &a) && a.dli_fbase == ME && a.dli_sname) { l += snprintf(b + l, sizeof b - l, "%.180s ", a.dli_sname); seen++; } }
  b[l++] = '\n'; write(W, b, l); IN = 0;
}
static int keep(int d, int c) { if (d >= 0 && d < 65536) C[d] = (signed char)c; return d; }
static ssize_t took(int d, ssize_t n) { if (n > 0 && d >= 0 && d < 65536 && C[d] >= 0 && N) { N[C[d] * 6 + 4]++; N[C[d] * 6 + 5] += n; if (MBPS) usleep((useconds_t)(n / MBPS)); } return n; }
static int t_open(const char *p, int f, ...) { va_list a; va_start(a, f); int m = f & O_CREAT ? va_arg(a, int) : 0; va_end(a); int c = of(p); ask(c, f & O_CREAT ? 3 : 0); tell(c, f & O_CREAT ? 3 : 0, -1, p); return keep(open(p, f, m), c); }
static int t_openat(int d, const char *p, int f, ...) { va_list a; va_start(a, f); int m = f & O_CREAT ? va_arg(a, int) : 0; va_end(a); int c = at(d, p); ask(c, f & O_CREAT ? 3 : 0); tell(c, f & O_CREAT ? 3 : 0, d, p); return keep(openat(d, p, f, m), c); }
static int t_close(int d) { if (d >= 0 && d < 65536) C[d] = -1; return close(d); }
static int t_stat(const char *p, struct stat *s) { ask(of(p), 1); tell(of(p), 1, -1, p); return stat(p, s); }
static int t_lstat(const char *p, struct stat *s) { ask(of(p), 1); tell(of(p), 1, -1, p); return lstat(p, s); }
static int t_fstatat(int d, const char *p, struct stat *s, int f) { ask(at(d, p), 1); tell(at(d, p), 1, d, p); return fstatat(d, p, s, f); }
static int t_access(const char *p, int m) { ask(of(p), 1); tell(of(p), 1, -1, p); return access(p, m); }
static DIR *t_opendir(const char *p) { int c = of(p); ask(c, 2); tell(c, 2, -1, p); DIR *d = opendir(p); if (d) keep(dirfd(d), c); return d; }
static int t_bulk(int d, void *l, void *b, size_t n, uint64_t o) { ask(d >= 0 && d < 65536 ? C[d] : -1, 2); return getattrlistbulk(d, l, b, n, o); }
static int t_mkdir(const char *p, mode_t m) { ask(of(p), 3); tell(of(p), 3, -1, p); return mkdir(p, m); }
static int t_rename(const char *a, const char *b) { int c = of(b); ask(c < 0 ? of(a) : c, 3); tell(c < 0 ? of(a) : c, 3, -1, b); return rename(a, b); }
static int t_unlink(const char *p) { ask(of(p), 3); tell(of(p), 3, -1, p); return unlink(p); }
static int t_clone(const char *a, const char *b, uint32_t f) { int c = of(b); ask(c < 0 ? of(a) : c, 3); tell(c < 0 ? of(a) : c, 3, -1, b); return clonefile(a, b, f); }
static int t_fclone(int s, int d, const char *b, uint32_t f) { ask(at(d, b), 3); return fclonefileat(s, d, b, f); }
static ssize_t t_read(int d, void *b, size_t n) { return took(d, read(d, b, n)); }
static ssize_t t_pread(int d, void *b, size_t n, off_t o) { return took(d, pread(d, b, n, o)); }
#define SWAP(a, b) __attribute__((used, section("__DATA,__interpose"))) static const struct { const void *n, *o; } s_##b = { (const void *)a, (const void *)b };
SWAP(t_open, open) SWAP(t_openat, openat) SWAP(t_close, close) SWAP(t_stat, stat) SWAP(t_lstat, lstat) SWAP(t_fstatat, fstatat) SWAP(t_access, access) SWAP(t_opendir, opendir) SWAP(t_bulk, getattrlistbulk)
SWAP(t_mkdir, mkdir) SWAP(t_rename, rename) SWAP(t_unlink, unlink) SWAP(t_clone, clonefile) SWAP(t_fclone, fclonefileat) SWAP(t_read, read) SWAP(t_pread, pread)
