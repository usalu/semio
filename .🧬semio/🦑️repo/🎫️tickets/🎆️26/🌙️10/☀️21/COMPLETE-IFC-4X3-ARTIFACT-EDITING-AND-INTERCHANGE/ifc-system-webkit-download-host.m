#import <AppKit/AppKit.h>
#import <WebKit/WebKit.h>

@interface Proof : NSObject <WKNavigationDelegate, WKScriptMessageHandler, WKDownloadDelegate>
@property WKWebView *view;
@property NSString *script;
@property NSURL *origin;
@property BOOL finished;
@property NSUInteger phases;
@property NSURL *downloadDestination;
@property WKDownload *download;
@property NSDictionary *probeResult;
@property BOOL didDownload;
@end

@implementation Proof
- (void)webView:(WKWebView *)web decidePolicyForNavigationAction:(WKNavigationAction *)action
    decisionHandler:(void (^)(WKNavigationActionPolicy))handler {
    if (!self.downloadDestination || !action.shouldPerformDownload) {
        handler(WKNavigationActionPolicyAllow);
        return;
    }
    NSString *prefix = [NSString stringWithFormat:@"blob:http://127.0.0.1:%@/", self.origin.port];
    handler(action.sourceFrame.mainFrame && [action.request.URL.absoluteString hasPrefix:prefix]
        ? WKNavigationActionPolicyDownload : WKNavigationActionPolicyCancel);
}
- (void)webView:(WKWebView *)web navigationAction:(WKNavigationAction *)action didBecomeDownload:(WKDownload *)download {
    if (!self.downloadDestination || self.download) { fprintf(stderr, "Unexpected native download\n"); exit(1); }
    self.download = download;
    download.delegate = self;
}
- (void)download:(WKDownload *)download decideDestinationUsingResponse:(NSURLResponse *)response
    suggestedFilename:(NSString *)name completionHandler:(void (^)(NSURL *))handler {
    handler(download == self.download && ![NSFileManager.defaultManager fileExistsAtPath:self.downloadDestination.path]
        ? self.downloadDestination : nil);
}
- (void)downloadDidFinish:(WKDownload *)download {
    if (download != self.download) exit(1);
    self.didDownload = YES;
    [self finishIfReady];
}
- (void)download:(WKDownload *)download didFailWithError:(NSError *)error resumeData:(NSData *)resumeData {
    fprintf(stderr, "Native download: %s\n", error.localizedDescription.UTF8String);
    exit(1);
}
- (void)webView:(WKWebView *)web didFinishNavigation:(WKNavigation *)navigation {
    [web evaluateJavaScript:self.script completionHandler:^(id value, NSError *error) {
        if (error) {
            fprintf(stderr, "JavaScript: %s\n", error.localizedDescription.UTF8String);
            exit(1);
        }
    }];
}
- (void)webView:(WKWebView *)web didFailNavigation:(WKNavigation *)navigation withError:(NSError *)error {
    fprintf(stderr, "Navigation: %s\n", error.localizedDescription.UTF8String);
    exit(1);
}
- (void)webView:(WKWebView *)web didFailProvisionalNavigation:(WKNavigation *)navigation withError:(NSError *)error {
    fprintf(stderr, "Navigation: %s\n", error.localizedDescription.UTF8String);
    exit(1);
}
- (void)userContentController:(WKUserContentController *)controller didReceiveScriptMessage:(WKScriptMessage *)message {
    WKSecurityOrigin *origin = message.frameInfo.securityOrigin;
    if (self.finished || !message.frameInfo.mainFrame || ![message.name isEqualToString:@"proof"] ||
        ![origin.protocol isEqualToString:@"http"] || ![origin.host isEqualToString:@"127.0.0.1"] ||
        origin.port != self.origin.port.integerValue || ![message.body isKindOfClass:NSDictionary.class]) {
        fprintf(stderr, "Rejected WebKit message\n");
        exit(1);
    }
    NSDictionary *body = message.body;
    if (body[@"phase"]) {
        NSSet *allowed = [NSSet setWithArray:@[@"start", @"vector", @"language", @"sample", @"selection", @"raster", @"edit", @"export"]];
        if (body.count != 1 || ![body[@"phase"] isKindOfClass:NSString.class] ||
            ![allowed containsObject:body[@"phase"]] || ++self.phases > 8) {
            fprintf(stderr, "Rejected WebKit phase\n"); exit(1);
        }
        fprintf(stderr, "WK phase: %s\n", [body[@"phase"] UTF8String]); fflush(stderr);
        return;
    }
    if (![body[@"ok"] isKindOfClass:NSNumber.class] || ![body[@"engine"] isKindOfClass:NSString.class]) exit(1);
    self.probeResult = body;
    [self finishIfReady];
}
- (void)finishIfReady {
    if (self.finished || !self.probeResult) return;
    NSMutableDictionary *body = [self.probeResult mutableCopy];
    if (self.downloadDestination && [body[@"ok"] boolValue]) {
        if (!self.didDownload) return;
        NSString *ifc = body[@"ifc"];
        NSData *bytes = [NSData dataWithContentsOfURL:self.downloadDestination];
        if (![ifc isKindOfClass:NSString.class] || ![bytes isEqualToData:[ifc dataUsingEncoding:NSUTF8StringEncoding]]) {
            fprintf(stderr, "Native download differs from exported IFC\n"); exit(1);
        }
        body[@"nativeDownload"] = @YES;
    }
    NSData *json = [NSJSONSerialization dataWithJSONObject:body options:0 error:nil];
    if (!json || json.length > 8000000) exit(1);
    fwrite(json.bytes, 1, json.length, stdout);
    fputc(10, stdout);
    fflush(stdout);
    self.finished = YES;
    [NSApp stop:nil];
    NSEvent *wake = [NSEvent otherEventWithType:NSEventTypeApplicationDefined location:NSZeroPoint
        modifierFlags:0 timestamp:0 windowNumber:0 context:nil subtype:0 data1:0 data2:0];
    [NSApp postEvent:wake atStart:NO];
}
@end

int main(int argc, const char **argv) {
    @autoreleasepool {
        if (argc != 3 && argc != 4) return 2;
        [NSApplication sharedApplication];
        Proof *proof = [Proof new];
        proof.origin = [NSURL URLWithString:[NSString stringWithUTF8String:argv[1]]];
        proof.script = [NSString stringWithContentsOfFile:[NSString stringWithUTF8String:argv[2]] encoding:NSUTF8StringEncoding error:nil];
        if (argc == 4) {
            NSString *path = [NSString stringWithUTF8String:argv[3]];
            if (!path.isAbsolutePath) return 2;
            proof.downloadDestination = [NSURL fileURLWithPath:path isDirectory:NO];
        }
        if (!proof.script || ![proof.origin.scheme isEqualToString:@"http"] ||
            ![proof.origin.host isEqualToString:@"127.0.0.1"] || !proof.origin.port) return 2;
        WKWebViewConfiguration *config = [WKWebViewConfiguration new];
        config.websiteDataStore = [WKWebsiteDataStore nonPersistentDataStore];
        [config.userContentController addScriptMessageHandler:proof name:@"proof"];
        proof.view = [[WKWebView alloc] initWithFrame:NSMakeRect(0, 0, 390, 844) configuration:config];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
        NSRect screen = NSScreen.mainScreen.visibleFrame;
        NSRect bounds = NSMakeRect(NSMinX(screen) + 16, NSMinY(screen) + 16, 390, 844);
        NSPanel *panel = [[NSPanel alloc] initWithContentRect:bounds
            styleMask:NSWindowStyleMaskBorderless | NSWindowStyleMaskNonactivatingPanel
            backing:NSBackingStoreBuffered defer:NO];
        panel.hidesOnDeactivate = NO;
        panel.ignoresMouseEvents = YES;
        panel.collectionBehavior = NSWindowCollectionBehaviorTransient | NSWindowCollectionBehaviorIgnoresCycle;
        panel.contentView = proof.view;
        [panel orderBack:nil];
        fprintf(stderr, "WK attached panel: visible=%d occlusion=%lu active=%d\n",
            panel.isVisible, (unsigned long)panel.occlusionState, NSApp.isActive);
        proof.view.navigationDelegate = proof;
        [proof.view loadRequest:[NSURLRequest requestWithURL:proof.origin]];
        NSTimer *timeout = [NSTimer scheduledTimerWithTimeInterval:45 repeats:NO block:^(NSTimer *timer) {
            fprintf(stderr, "Timed out\n"); exit(1);
        }];
        [NSApp run];
        [timeout invalidate];
        [panel orderOut:nil];
        [proof.view stopLoading];
        [config.userContentController removeScriptMessageHandlerForName:@"proof"];
        proof.view.navigationDelegate = nil;
        return proof.finished ? 0 : 1;
    }
}
