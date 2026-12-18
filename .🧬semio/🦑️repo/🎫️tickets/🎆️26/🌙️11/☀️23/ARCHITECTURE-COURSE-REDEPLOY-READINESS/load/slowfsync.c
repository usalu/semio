/* 🐢️ Interposes fsync so every flush takes SLOWFSYNC_MS more, to approximate a cheap VM disk. Build and use: see run.sh (SLOWFSYNC_MS) */
#include <stdlib.h>
#include <unistd.h>
static int slow_fsync(int fd) {
  const char *ms = getenv("SLOWFSYNC_MS");
  if (ms) usleep((useconds_t)(atoi(ms) * 1000));
  return fsync(fd);
}
__attribute__((used)) static struct { const void *replacement; const void *replacee; } interposers[] __attribute__((section("__DATA,__interpose"))) = { { (const void *)slow_fsync, (const void *)fsync } };
