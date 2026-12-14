#import <AppKit/AppKit.h>
#include <errno.h>
#include <stdint.h>
#import <ApplicationServices/ApplicationServices.h>
#import <ScreenCaptureKit/ScreenCaptureKit.h>
#import <ImageIO/ImageIO.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>

static void fail(NSString *code) { fprintf(stderr, "%s\n", code.UTF8String); exit(1); }
static id attribute(AXUIElementRef element, CFStringRef name) { CFTypeRef value = NULL; return AXUIElementCopyAttributeValue(element, name, &value) == kAXErrorSuccess ? CFBridgingRelease(value) : nil; }
static BOOL rectOf(AXUIElementRef element, CGRect *rect) {
  id position = attribute(element, kAXPositionAttribute), size = attribute(element, kAXSizeAttribute);
  CGPoint p; CGSize s;
  if (!position || !size || CFGetTypeID((__bridge CFTypeRef)position) != AXValueGetTypeID() || CFGetTypeID((__bridge CFTypeRef)size) != AXValueGetTypeID() || !AXValueGetValue((__bridge AXValueRef)position, kAXValueCGPointType, &p) || !AXValueGetValue((__bridge AXValueRef)size, kAXValueCGSizeType, &s)) return NO;
  *rect = (CGRect){p, s}; return YES;
}
static BOOL sameRect(CGRect a, CGRect b) { return fabs(a.origin.x-b.origin.x)<1 && fabs(a.origin.y-b.origin.y)<1 && fabs(a.size.width-b.size.width)<1 && fabs(a.size.height-b.size.height)<1; }
static NSArray *windows(pid_t pid) { AXUIElementRef app = AXUIElementCreateApplication(pid); AXUIElementSetMessagingTimeout(app, 2); id values = attribute(app, kAXWindowsAttribute); CFRelease(app); return [values isKindOfClass:NSArray.class] ? values : @[]; }
static AXUIElementRef match(pid_t pid, SCWindow *window) {
  NSArray *items = windows(pid); AXUIElementRef found = NULL; NSUInteger count = 0;
  for (id item in items) { AXUIElementRef ax = (__bridge AXUIElementRef)item; CGRect rect; id title = attribute(ax, kAXTitleAttribute); if ([title isKindOfClass:NSString.class] && window.title && [title isEqual:window.title] && rectOf(ax, &rect) && sameRect(rect, window.frame)) { found = ax; count++; } }
  return count == 1 ? (AXUIElementRef)CFRetain(found) : NULL;
}
static SCShareableContent *content(void) {
  dispatch_semaphore_t sem = dispatch_semaphore_create(0); __block SCShareableContent *result; __block NSError *error;
  [SCShareableContent getShareableContentExcludingDesktopWindows:YES onScreenWindowsOnly:YES completionHandler:^(SCShareableContent *value, NSError *err) { result=value; error=err; dispatch_semaphore_signal(sem); }];
  if (dispatch_semaphore_wait(sem, dispatch_time(DISPATCH_TIME_NOW, 10*NSEC_PER_SEC)) || error || !result) fail(@"capture-unavailable"); return result;
}
static void visit(AXUIElementRef item, NSMutableArray *nodes, NSUInteger depth) {
  if (depth > 30 || nodes.count >= 10000) fail(@"accessibility-limit");
  NSMutableDictionary *node = [NSMutableDictionary dictionary];
  for (NSString *key in @[(id)kAXRoleAttribute,(id)kAXTitleAttribute,(id)kAXDescriptionAttribute,(id)kAXValueAttribute,(id)kAXIdentifierAttribute]) { id value = attribute(item, (__bridge CFStringRef)key); if ([value isKindOfClass:NSString.class]) { if ([value length] > 4096) fail(@"accessibility-limit"); node[key]=value; } }
  [nodes addObject:node]; id children = attribute(item, kAXChildrenAttribute);
  if ([children isKindOfClass:NSArray.class]) for (id child in children) { if (CFGetTypeID((__bridge CFTypeRef)child) == AXUIElementGetTypeID()) visit((__bridge AXUIElementRef)child, nodes, depth+1); }
}
int main(int argc, const char **argv) { @autoreleasepool {
  if (argc == 3 && !strcmp(argv[1], "--inspect")) {
    pid_t pid = (pid_t)strtol(argv[2], NULL, 10); if (pid < 2) fail(@"invalid-arguments");
    NSMutableArray *rows = [NSMutableArray array]; NSArray *all = CFBridgingRelease(CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements, kCGNullWindowID));
    for (NSDictionary *row in all) if ([row[(id)kCGWindowOwnerPID] intValue] == pid) { NSMutableDictionary *item = [NSMutableDictionary dictionary]; for (id key in @[(id)kCGWindowNumber,(id)kCGWindowOwnerPID,(id)kCGWindowBounds,(id)kCGWindowName]) if (row[key]) item[key]=row[key]; [rows addObject:item]; }
    NSData *data = [NSJSONSerialization dataWithJSONObject:@{@"accessibilityTrusted":@(AXIsProcessTrusted()),@"screenCaptureGranted":@(CGPreflightScreenCaptureAccess()),@"windows":rows} options:0 error:nil]; if (!data) fail(@"inspect-failed"); fwrite(data.bytes,1,data.length,stdout); putchar('\n'); return 0;
  }
  if (argc != 6) fail(@"invalid-arguments");
  errno = 0; char *end = NULL; unsigned long long parsed = strtoull(argv[5], &end, 10);
  if (errno || !argv[5][0] || argv[5][0] == '0' || strspn(argv[5], "0123456789") != strlen(argv[5]) || !end || *end || parsed == 0 || parsed > UINT32_MAX) fail(@"invalid-arguments");
  CGWindowID expectedWindowID = (CGWindowID)parsed;
  if (!AXIsProcessTrusted()) fail(@"accessibility-denied");
  if (!CGPreflightScreenCaptureAccess()) fail(@"screen-capture-denied");
  if (@available(macOS 14.0, *)) {
    pid_t pid = (pid_t)strtol(argv[1], NULL, 10); if (pid < 2) fail(@"invalid-arguments");
    SCWindow *selected = nil; AXUIElementRef selectedAX = NULL; NSUInteger matches = 0;
    for (SCWindow *window in content().windows) if (window.owningApplication.processID == pid) { AXUIElementRef ax = match(pid, window); if (ax) { matches++; selected=window; if (selectedAX) CFRelease(selectedAX); selectedAX=ax; } }
    if (matches != 1) fail(@"window-not-unique");
    if (selected.windowID != expectedWindowID) fail(@"window-mismatch");
    CGWindowID windowID = selected.windowID; CGRect frame = selected.frame; NSString *title = selected.title;
    SCContentFilter *filter = [[SCContentFilter alloc] initWithDesktopIndependentWindow:selected]; SCStreamConfiguration *config = [SCStreamConfiguration new]; config.width = (size_t)ceil(frame.size.width * 2); config.height = (size_t)ceil(frame.size.height * 2); config.showsCursor = NO;
    if (!config.width || !config.height || config.width > 16384 || config.height > 16384) fail(@"capture-limit");
    dispatch_semaphore_t sem = dispatch_semaphore_create(0); __block CGImageRef image = NULL; __block NSError *error;
    [SCScreenshotManager captureImageWithFilter:filter configuration:config completionHandler:^(CGImageRef value, NSError *err) { if (value) image=CGImageRetain(value); error=err; dispatch_semaphore_signal(sem); }];
    if (dispatch_semaphore_wait(sem, dispatch_time(DISPATCH_TIME_NOW, 10*NSEC_PER_SEC)) || error || !image) fail(@"capture-failed");
    NSMutableArray *nodes = [NSMutableArray array]; visit(selectedAX, nodes, 0);
    NSData *ax = [NSJSONSerialization dataWithJSONObject:@{@"nodes":nodes} options:0 error:nil]; if (!ax || ax.length > 4194304 || ![[[NSString alloc] initWithData:ax encoding:NSUTF8StringEncoding] containsString:[NSString stringWithUTF8String:argv[2]]]) fail(@"witness-missing");
    SCWindow *again = nil; NSUInteger count = 0; for (SCWindow *window in content().windows) if (window.owningApplication.processID == pid) { AXUIElementRef candidate = match(pid,window); if (candidate) { count++; if (window.windowID == windowID && [window.title isEqual:title] && sameRect(window.frame,frame) && CFEqual(candidate,selectedAX)) again=window; CFRelease(candidate); } }
    if (count != 1 || !again || again.windowID != expectedWindowID) fail(@"window-changed"); CFRelease(selectedAX);
    NSURL *url = [NSURL fileURLWithPath:[NSString stringWithUTF8String:argv[3]]]; CGImageDestinationRef dest = CGImageDestinationCreateWithURL((__bridge CFURLRef)url, (__bridge CFStringRef)UTTypePNG.identifier, 1, NULL); if (!dest) fail(@"write-failed"); CGImageDestinationAddImage(dest,image,NULL); BOOL ok = CGImageDestinationFinalize(dest); CFRelease(dest); CGImageRelease(image); if (!ok || ![ax writeToFile:[NSString stringWithUTF8String:argv[4]] atomically:YES]) fail(@"write-failed");
    printf("%u\n", windowID); return 0;
  } else fail(@"unsupported-host");
} }
