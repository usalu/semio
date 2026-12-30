import AppKit
import Foundation
import WebKit

final class ResultHandler: NSObject, WKScriptMessageHandler {
  func userContentController(_ content: WKUserContentController, didReceive message: WKScriptMessage) {
    guard JSONSerialization.isValidJSONObject(message.body),
          let result = try? JSONSerialization.data(withJSONObject: message.body),
          let response = String(data: result, encoding: .utf8) else { exit(1) }
    print(response)
    exit(0)
  }
}

let application = NSApplication.shared
application.setActivationPolicy(.accessory)
let configuration = WKWebViewConfiguration()
configuration.websiteDataStore = .nonPersistent()
let handler = ResultHandler()
configuration.userContentController.add(handler, name: "result")
let web = WKWebView(frame: CGRect(x: 0, y: 0, width: 100, height: 100), configuration: configuration)
let window = NSWindow(contentRect: NSRect(x: 10, y: 80, width: 10, height: 10), styleMask: [.borderless], backing: .buffered, defer: false)
window.contentView = web
window.ignoresMouseEvents = true
window.alphaValue = 0.05
window.orderFrontRegardless()
web.load(URLRequest(url: URL(string: CommandLine.arguments[1])!))
DispatchQueue.main.asyncAfter(deadline: .now() + 30) {
  print("System WebKit worker probe timed out")
  exit(1)
}
application.run()
