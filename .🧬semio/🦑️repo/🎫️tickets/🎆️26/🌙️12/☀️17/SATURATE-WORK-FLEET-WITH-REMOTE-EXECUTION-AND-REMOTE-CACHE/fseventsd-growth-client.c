/* FSEvents probe client: watches argv[1], prints delivered counts. argv[2] "block" sleeps forever in the callback (a client that does not drain). */
#include <CoreServices/CoreServices.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>
static long total, dropped; static int block;
static void cb(ConstFSEventStreamRef s, void *i, size_t n, void *p, const FSEventStreamEventFlags f[], const FSEventStreamEventId id[]) {
  total += n;
  for (size_t k = 0; k < n; k++) if (f[k] & (kFSEventStreamEventFlagUserDropped | kFSEventStreamEventFlagKernelDropped | kFSEventStreamEventFlagMustScanSubDirs)) dropped++;
  fprintf(stderr, "delivered=%ld dropped=%ld\n", total, dropped);
  if (block) for (;;) pause();
}
int main(int argc, char **argv) {
  block = argc > 2 && strcmp(argv[2], "block") == 0;
  CFStringRef path = CFStringCreateWithCString(NULL, argv[1], kCFStringEncodingUTF8);
  CFArrayRef paths = CFArrayCreate(NULL, (const void **)&path, 1, &kCFTypeArrayCallBacks);
  FSEventStreamRef stream = FSEventStreamCreate(NULL, cb, NULL, paths, kFSEventStreamEventIdSinceNow, 0.05, kFSEventStreamCreateFlagFileEvents | kFSEventStreamCreateFlagNoDefer);
  FSEventStreamSetDispatchQueue(stream, dispatch_queue_create("probe", NULL));
  if (!FSEventStreamStart(stream)) return 1;
  fprintf(stderr, "ready\n");
  for (;;) pause();
}
