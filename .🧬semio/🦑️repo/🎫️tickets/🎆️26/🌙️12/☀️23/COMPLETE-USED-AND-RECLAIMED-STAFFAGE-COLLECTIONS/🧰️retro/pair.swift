/// 🪞️ Stacks the left part of several sheets into one picture to compare before and after: `swiftc -O pair.swift -o <bin>`, then `<bin> <out.png> <width> <sheet>...`.
import CoreGraphics
import Foundation
import ImageIO
import UniformTypeIdentifiers

let width = Int(CommandLine.arguments[2])!
let pictures = CommandLine.arguments.dropFirst(3).map { path -> CGImage in
  let source = CGImageSourceCreateWithURL(URL(fileURLWithPath: path) as CFURL, nil)!
  let picture = CGImageSourceCreateImageAtIndex(source, 0, nil)!
  return picture.cropping(to: CGRect(x: 0, y: 0, width: min(width, picture.width), height: picture.height))!
}
let height = pictures.reduce(0) { $0 + $1.height }
let canvas = CGContext(data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
canvas.setFillColor(CGColor(red: 1, green: 1, blue: 1, alpha: 1))
canvas.fill(CGRect(x: 0, y: 0, width: width, height: height))
var top = height
for picture in pictures {
  top -= picture.height
  canvas.draw(picture, in: CGRect(x: 0, y: top, width: picture.width, height: picture.height))
}
let target = CGImageDestinationCreateWithURL(URL(fileURLWithPath: CommandLine.arguments[1]) as CFURL, UTType.png.identifier as CFString, 1, nil)!
CGImageDestinationAddImage(target, canvas.makeImage()!, nil)
print(CommandLine.arguments[1], pictures.count, CGImageDestinationFinalize(target))
