/// 🧭️ Runs steps in the system's WebKit, the engine of Safari, at a phone's size: `course-webkit <url> <steps.json> <output directory>`.
/// A step is `{"name", "js"}` (an async function body whose value is printed), with an optional `"shot": true` and `"size": [w, h]`.
import AppKit
import WebKit

struct Step: Decodable { let name: String; let js: String?; let shot: Bool?; let size: [Double]? }

final class Runner: NSObject, WKNavigationDelegate {
  let view: WKWebView
  let window: NSWindow
  let steps: [Step]
  let output: URL
  init(steps: [Step], output: URL) {
    let configuration = WKWebViewConfiguration()
    configuration.websiteDataStore = .nonPersistent()
    let frame = NSRect(x: 0, y: 0, width: 375, height: 812)
    view = WKWebView(frame: frame, configuration: configuration)
    window = NSWindow(contentRect: frame, styleMask: [.borderless], backing: .buffered, defer: false)
    self.steps = steps
    self.output = output
    super.init()
    window.contentView = view
    window.orderBack(nil)
    view.navigationDelegate = self
  }
  var started = false
  func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
    guard !started else { return }
    started = true
    Task { @MainActor in
      for step in steps {
        if let size = step.size { window.setContentSize(NSSize(width: size[0], height: size[1])); try? await Task.sleep(nanoseconds: 800_000_000) }
        if let js = step.js {
          do { print("\(step.name): \(try await view.callAsyncJavaScript(js, contentWorld: .page) ?? "-")") } catch { print("\(step.name): FAILED \((error as NSError).userInfo["WKJavaScriptExceptionMessage"] ?? error)") }
        }
        if step.shot == true, let image = try? await view.takeSnapshot(configuration: nil), let tiff = image.tiffRepresentation, let bitmap = NSBitmapImageRep(data: tiff) {
          try? bitmap.representation(using: .png, properties: [:])?.write(to: output.appendingPathComponent("\(step.name).png"))
        }
        fflush(stdout)
      }
      exit(0)
    }
  }
}

let arguments = CommandLine.arguments
let steps = try! JSONDecoder().decode([Step].self, from: Data(contentsOf: URL(fileURLWithPath: arguments[2])))
let application = NSApplication.shared
application.setActivationPolicy(.accessory)
let runner = Runner(steps: steps, output: URL(fileURLWithPath: arguments[3]))
runner.view.load(URLRequest(url: URL(string: arguments[1])!))
DispatchQueue.main.asyncAfter(deadline: .now() + 240) { print("TIMEOUT"); exit(1) }
application.run()
