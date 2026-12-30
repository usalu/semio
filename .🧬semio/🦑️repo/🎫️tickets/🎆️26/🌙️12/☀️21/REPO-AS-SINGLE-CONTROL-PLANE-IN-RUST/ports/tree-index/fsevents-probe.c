// 🩺️ Where a journal listing spends its time on macOS. Build: clang -O2 fsevents-probe.c -framework CoreServices -o probe
// Usage: probe <folder below the volume> <rounds> [event ids to reach back]. Writes and removes marker files in that folder only.
#include <CoreServices/CoreServices.h>
#include <pthread.h>
#include <sys/mount.h>
#include <sys/stat.h>
#include <sys/time.h>
#include <unistd.h>

typedef struct {
  pthread_mutex_t lock;
  pthread_cond_t wake;
  char marker[2048];
  int done, seen;
  long events;
  double first, done_at, seen_at;
} Shared;

static dev_t device;
static size_t stripped;
static int relative;

static const char *below_volume(const char *path) {
  path += stripped;
  while (*path == '/') path++;
  return path;
}

static double now(void) {
  struct timeval t;
  gettimeofday(&t, NULL);
  return t.tv_sec * 1e3 + t.tv_usec / 1e3;
}

static void deliver(ConstFSEventStreamRef stream, void *info, size_t count, void *paths, const FSEventStreamEventFlags flags[], const FSEventStreamEventId ids[]) {
  Shared *s = info;
  pthread_mutex_lock(&s->lock);
  if (s->first == 0) s->first = now();
  for (size_t i = 0; i < count; i++) {
    if (flags[i] & kFSEventStreamEventFlagHistoryDone) { s->done = 1; s->done_at = now(); continue; }
    s->events++;
    if (!s->seen && strcmp(((char **)paths)[i], relative ? below_volume(s->marker) : s->marker) == 0) { s->seen = 1; s->seen_at = now(); }
  }
  pthread_cond_broadcast(&s->wake);
  pthread_mutex_unlock(&s->lock);
}

static FSEventStreamRef open_stream(const char *root, FSEventStreamEventId since, double latency, int flags, Shared *s, dispatch_queue_t queue) {
  CFStringRef text = CFStringCreateWithCString(NULL, relative ? below_volume(root) : root, kCFStringEncodingUTF8);
  CFArrayRef array = CFArrayCreate(NULL, (const void **)&text, 1, &kCFTypeArrayCallBacks);
  FSEventStreamContext context = {0, s, NULL, NULL, NULL};
  FSEventStreamRef stream = relative ? FSEventStreamCreateRelativeToDevice(NULL, deliver, &context, device, array, since, latency, flags) : FSEventStreamCreate(NULL, deliver, &context, array, since, latency, flags);
  FSEventStreamSetDispatchQueue(stream, queue);
  FSEventStreamStart(stream);
  CFRelease(array);
  CFRelease(text);
  return stream;
}

static void close_stream(FSEventStreamRef stream) {
  FSEventStreamStop(stream);
  FSEventStreamInvalidate(stream);
  FSEventStreamRelease(stream);
}

static int await(Shared *s, int *what, double patience) {
  double end = now() + patience;
  struct timespec until = {(time_t)(end / 1e3), (long)((end - (time_t)(end / 1e3) * 1e3) * 1e6)};
  pthread_mutex_lock(&s->lock);
  while (!*what && pthread_cond_timedwait(&s->wake, &s->lock, &until) == 0) {}
  int reached = *what;
  pthread_mutex_unlock(&s->lock);
  return reached;
}

static void mark(Shared *s, const char *root, int number) {
  snprintf(s->marker, sizeof s->marker, "%s/.probe-marker-%d-%d", root, getpid(), number);
  FILE *f = fopen(s->marker, "w");
  if (f) fclose(f);
}

static int ascending(const void *a, const void *b) { return (*(double *)a > *(double *)b) - (*(double *)a < *(double *)b); }

static void spread(const char *name, double *values, int count) {
  qsort(values, count, sizeof *values, ascending);
  printf("  %-34s median %8.1f  p90 %8.1f  max %8.1f ms\n", name, values[count / 2], values[count * 9 / 10], values[count - 1]);
}

int main(int argc, char **argv) {
  char root[2048];
  if (argc < 3 || !realpath(argv[1], root)) return 2;
  int rounds = atoi(argv[2]) < 100 ? atoi(argv[2]) : 100;
  dispatch_queue_t queue = dispatch_queue_create("probe", NULL);
  struct stat meta;
  struct statfs volume;
  if (stat(root, &meta) || statfs(root, &volume)) return 2;
  device = meta.st_dev;
  stripped = strncmp(root, volume.f_mntonname, strlen(volume.f_mntonname)) ? 0 : strlen(volume.f_mntonname);
  if (argc > 3) {
    for (relative = 0; relative < 2; relative++) {
      double history[100];
      long events = 0;
      for (int r = 0; r < rounds; r++) {
        Shared s = {.lock = PTHREAD_MUTEX_INITIALIZER, .wake = PTHREAD_COND_INITIALIZER};
        FSEventStreamEventId since = FSEventsGetCurrentEventId() - strtoull(argv[3], NULL, 10);
        double begin = now();
        FSEventStreamRef stream = open_stream(root, since, 0.0, kFSEventStreamCreateFlagFileEvents, &s, queue);
        int done = await(&s, &s.done, 60000);
        history[r] = (done ? s.done_at : now()) - begin;
        close_stream(stream);
        dispatch_sync(queue, ^{});
        events = s.events;
      }
      printf("replay from %s event ids back, %s stream: %ld events\n", argv[3], relative ? "device" : "path", events);
      spread("history done", history, rounds);
    }
    return 0;
  }
  for (relative = 0; relative < 2; relative++) {
  printf("== %s stream\n", relative ? "device" : "path");
  struct { const char *name; double latency; int flags; } kinds[] = {
      {"latency 10ms, NoDefer (as built)", 0.01, kFSEventStreamCreateFlagNoDefer | kFSEventStreamCreateFlagFileEvents},
      {"latency 0, NoDefer", 0.0, kFSEventStreamCreateFlagNoDefer | kFSEventStreamCreateFlagFileEvents},
      {"latency 0", 0.0, kFSEventStreamCreateFlagFileEvents},
  };
  for (int k = 0; k < 3; k++) {
    double start[100], history[100], marker[100], passes[100], events = 0;
    int lost = 0, flushed = 0;
    for (int r = 0; r < rounds; r++) {
      Shared s = {.lock = PTHREAD_MUTEX_INITIALIZER, .wake = PTHREAD_COND_INITIALIZER};
      FSEventStreamEventId since = FSEventsGetCurrentEventId();
      mark(&s, root, k * 1000 + r);
      double begin = now();
      FSEventStreamRef stream = open_stream(root, since, kinds[k].latency, kinds[k].flags, &s, queue);
      start[r] = now() - begin;
      await(&s, &s.done, 20000);
      history[r] = s.done_at - begin;
      passes[r] = s.seen && s.seen_at <= s.done_at;
      flushed += (int)passes[r];
      if (!await(&s, &s.seen, 20000)) lost++;
      marker[r] = s.seen_at - begin;
      events += s.events;
      close_stream(stream);
      dispatch_sync(queue, ^{});
      unlink(s.marker);
    }
    printf("replay, %s: marker inside the history in %d of %d, never in %d, %.0f events per replay\n", kinds[k].name, flushed, rounds, lost, events / rounds);
    spread("create and start the stream", start, rounds);
    spread("history done", history, rounds);
    spread("marker delivered (same stream)", marker, rounds);
  }
  for (int k = 0; k < 3; k++) {
    for (int flush = 0; flush < 2; flush++) {
      Shared s = {.lock = PTHREAD_MUTEX_INITIALIZER, .wake = PTHREAD_COND_INITIALIZER};
      FSEventStreamRef stream = open_stream(root, kFSEventStreamEventIdSinceNow, kinds[k].latency, kinds[k].flags, &s, queue);
      usleep(200000);
      double marker[100];
      int lost = 0;
      for (int r = 0; r < rounds; r++) {
        pthread_mutex_lock(&s.lock);
        s.seen = 0;
        mark(&s, root, 9000 + k * 1000 + flush * 500 + r);
        pthread_mutex_unlock(&s.lock);
        double begin = now();
        if (flush) FSEventStreamFlushSync(stream);
        if (!await(&s, &s.seen, 20000)) lost++;
        marker[r] = (s.seen ? s.seen_at : now()) - begin;
        unlink(s.marker);
        usleep(30000);
      }
      printf("resident stream, %s%s: never in %d\n", kinds[k].name, flush ? ", FlushSync" : "", lost);
      spread("marker delivered", marker, rounds);
      close_stream(stream);
      dispatch_sync(queue, ^{});
    }
  }
  }
  return 0;
}
