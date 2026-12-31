import PDFKit
import AppKit
let d = PDFDocument(url: URL(fileURLWithPath: CommandLine.arguments[1]))!
let p = d.page(at: Int(CommandLine.arguments[2])!)!
let i = p.thumbnail(of: NSSize(width: 1600, height: 1600), for: .mediaBox)
try! NSBitmapImageRep(data: i.tiffRepresentation!)!.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: CommandLine.arguments[3]))
