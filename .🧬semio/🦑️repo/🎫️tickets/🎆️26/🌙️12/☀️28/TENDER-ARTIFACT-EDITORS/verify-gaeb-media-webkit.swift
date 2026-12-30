import AppKit
import Foundation
import WebKit

final class PNGProbe: NSObject, WKScriptMessageHandler {
  func userContentController(_ content: WKUserContentController, didReceive message: WKScriptMessage) {
    guard let result = message.body as? [Int], result == [3, 2, 18, 76, 137, 255] else {
      print("Unexpected WebKit image result", message.body)
      exit(1)
    }
    print("System WebKit decoded the fixture to the expected dimensions and pixel.")
    exit(0)
  }
}

let fixture = try JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[1]))) as! [String: Any]
let encoded = fixture["base64"] as! String
let configuration = WKWebViewConfiguration()
let handler = PNGProbe()
configuration.userContentController.add(handler, name: "result")
let web = WKWebView(frame: CGRect(x: 0, y: 0, width: 100, height: 100), configuration: configuration)
web.loadHTMLString("""
<!doctype html>
<script>
(async () => {
  const bytes = Uint8Array.from(atob("\(encoded)"), c => c.charCodeAt(0));
  const image = new Image();
  const url = URL.createObjectURL(new Blob([bytes], {type: "image/png"}));
  image.src = url;
  await image.decode();
  URL.revokeObjectURL(url);
  const c = document.createElement('canvas').getContext('2d');
  c.drawImage(image, 0, 0);
  window.webkit.messageHandlers.result.postMessage([image.naturalWidth, image.naturalHeight, ...c.getImageData(0, 0, 1, 1).data]);
})().catch(error => window.webkit.messageHandlers.result.postMessage(error.message));
</script>
""", baseURL: nil)
DispatchQueue.main.asyncAfter(deadline: .now() + 15) {
  print("System WebKit preview timed out")
  exit(1)
}
RunLoop.main.run()
