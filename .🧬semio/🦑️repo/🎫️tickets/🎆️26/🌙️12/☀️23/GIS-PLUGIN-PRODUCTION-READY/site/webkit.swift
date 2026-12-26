// 🧭️ Opens a page in Safari's engine (WKWebView, nothing stored on disk unless the last argument is "keep"), runs scripts and takes timed snapshots. Build: swiftc -O webkit.swift -o <tool>. Usage: <tool> <url> <output folder> <width>x<height> <ms|script.js> …
import AppKit
import WebKit

final class Driver: NSObject, WKNavigationDelegate, WKScriptMessageHandler {
  let view: WKWebView, window: NSWindow, out: URL, steps: [String], start = Date()
  init(url: URL, out: URL, size: NSSize, steps: [String]) {
    let configuration = WKWebViewConfiguration()
    configuration.websiteDataStore = .nonPersistent()
    configuration.preferences.inactiveSchedulingPolicy = .none
    configuration.userContentController.addUserScript(WKUserScript(source: "for (const level of ['error','warn']) { const old = console[level]; console[level] = (...parts) => { webkit.messageHandlers.log.postMessage(level + ' ' + parts.map(String).join(' ').slice(0, 400)); old(...parts); }; } addEventListener('error', (event) => webkit.messageHandlers.log.postMessage('uncaught ' + event.message)); addEventListener('unhandledrejection', (event) => webkit.messageHandlers.log.postMessage('rejected ' + event.reason));", injectionTime: .atDocumentStart, forMainFrameOnly: true))
    view = WKWebView(frame: NSRect(origin: .zero, size: size), configuration: configuration)
    window = NSWindow(contentRect: view.frame, styleMask: [.borderless], backing: .buffered, defer: false)
    self.out = out; self.steps = steps
    super.init()
    configuration.userContentController.add(self, name: "log")
    view.navigationDelegate = self
    window.contentView = view
    window.level = .init(rawValue: Int(CGWindowLevelForKey(.desktopWindow)) - 1)
    window.setFrameOrigin(NSPoint(x: 0, y: 0))
    window.ignoresMouseEvents = true
    window.orderFrontRegardless()
    view.load(URLRequest(url: url))
    Task { await run() }
  }
  func userContentController(_: WKUserContentController, didReceive message: WKScriptMessage) { print(message.body) }
  func webViewWebContentProcessDidTerminate(_: WKWebView) { print("CRASHED: the page's process was ended") }
  @MainActor func run() async {
    for step in steps {
      if step.hasSuffix(".js") {
        do { if let text = try await view.callAsyncJavaScript("return await (0, eval)(source)", arguments: ["source": try String(contentsOfFile: step, encoding: .utf8)], contentWorld: .page) as? String { print(text) } } catch { print("script", step, error.localizedDescription) }
        continue
      }
      let due = start.addingTimeInterval(Double(step)! / 1000).timeIntervalSinceNow
      if due > 0 { try? await Task.sleep(nanoseconds: UInt64(due * 1e9)) }
      let at = Int(Date().timeIntervalSince(start) * 1000)
      if let image = try? await view.takeSnapshot(configuration: nil), let tiff = image.tiffRepresentation, let data = NSBitmapImageRep(data: tiff)?.representation(using: .jpeg, properties: [.compressionFactor: 0.6]) {
        try? data.write(to: out.appendingPathComponent(String(format: "%06d.jpg", at)))
      }
    }
    exit(0)
  }
}
setvbuf(stdout, nil, _IONBF, 0)
let arguments = CommandLine.arguments, size = arguments[3].split(separator: "x").map { Double($0)! }
let folder = URL(fileURLWithPath: arguments[2]); try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
let app = NSApplication.shared; app.setActivationPolicy(.prohibited)
let driver = Driver(url: URL(string: arguments[1])!, out: folder, size: NSSize(width: size[0], height: size[1]), steps: Array(arguments[4...]))
app.run()
