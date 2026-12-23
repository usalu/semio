/* Creates and destroys argv[2] streams on argv[1], keeping argv[3] alive at once. argv[4] "leave" exits without invalidating the live ones. */
#include <CoreServices/CoreServices.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
static void cb(ConstFSEventStreamRef s, void *i, size_t n, void *p, const FSEventStreamEventFlags f[], const FSEventStreamEventId id[]) {}
int main(int argc, char **argv) {
  int total = atoi(argv[2]), keep = atoi(argv[3]); int leave = argc > 4 && strcmp(argv[4], "leave") == 0;
  CFStringRef path = CFStringCreateWithCString(NULL, argv[1], kCFStringEncodingUTF8);
  CFArrayRef paths = CFArrayCreate(NULL, (const void **)&path, 1, &kCFTypeArrayCallBacks);
  dispatch_queue_t q = dispatch_queue_create("churn", NULL);
  FSEventStreamRef *live = calloc(keep, sizeof *live);
  for (int i = 0; i < total; i++) {
    int slot = i % keep;
    if (live[slot]) { FSEventStreamStop(live[slot]); FSEventStreamInvalidate(live[slot]); FSEventStreamRelease(live[slot]); }
    live[slot] = FSEventStreamCreate(NULL, cb, NULL, paths, kFSEventStreamEventIdSinceNow, 0.05, kFSEventStreamCreateFlagFileEvents);
    FSEventStreamSetDispatchQueue(live[slot], q);
    FSEventStreamStart(live[slot]);
  }
  if (!leave) for (int s = 0; s < keep; s++) if (live[s]) { FSEventStreamStop(live[s]); FSEventStreamInvalidate(live[s]); FSEventStreamRelease(live[s]); }
  return 0;
}
