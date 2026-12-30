/// 🖼️ Joins the six kept contact sheets of one asset into one picture for review: `swiftc -O sheet.swift -o <bin>`, then `<bin> <folder of the asset>` writes `review.png` there.
import CoreGraphics
import Foundation
import ImageIO
import UniformTypeIdentifiers

let folder = URL(fileURLWithPath: CommandLine.arguments[1])
let order = ["-s50.png", "-s100.png", "-s200.png", "-s500.png", "-pose-", "-clip-"]
let names = try FileManager.default.contentsOfDirectory(atPath: folder.path).sorted()
let pictures = order.compactMap { part in names.first { $0.contains(part) } }.map { name -> CGImage in
  let source = CGImageSourceCreateWithURL(folder.appendingPathComponent(name) as CFURL, nil)!
  return CGImageSourceCreateImageAtIndex(source, 0, nil)!
}
let width = 950, height = 440
let canvas = CGContext(data: nil, width: 2 * width, height: 3 * height, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
canvas.setFillColor(CGColor(red: 1, green: 1, blue: 1, alpha: 1))
canvas.fill(CGRect(x: 0, y: 0, width: 2 * width, height: 3 * height))
canvas.interpolationQuality = .high
for (index, picture) in pictures.enumerated() {
  let factor = min(Double(width) / Double(picture.width), Double(height) / Double(picture.height))
  canvas.draw(picture, in: CGRect(x: Double(index % 2 * width), y: Double((2 - index / 2) * height), width: Double(picture.width) * factor, height: Double(picture.height) * factor))
}
let target = CGImageDestinationCreateWithURL(folder.appendingPathComponent("review.png") as CFURL, UTType.png.identifier as CFString, 1, nil)!
CGImageDestinationAddImage(target, canvas.makeImage()!, nil)
print(folder.lastPathComponent, pictures.count, CGImageDestinationFinalize(target))
