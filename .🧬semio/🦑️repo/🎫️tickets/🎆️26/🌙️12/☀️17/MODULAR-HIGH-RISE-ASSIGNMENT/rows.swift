import Foundation
import AppKit

/// 📏️ Prints the vertical runs of a page PNG between x0 and x1 as R (rule) or T (ink) with pixel gaps: rows.swift <png> <x0> <x1>
let a = CommandLine.arguments
let rep = NSBitmapImageRep(data: try Data(contentsOf: URL(fileURLWithPath: a[1])))!
let x0 = Int(a[2])!, x1 = Int(a[3])!
func lum(_ x: Int, _ y: Int) -> Double { let c = rep.colorAt(x: x, y: y)!.usingColorSpace(.deviceRGB)!; return 0.3 * c.redComponent + 0.59 * c.greenComponent + 0.11 * c.blueComponent }
var bg = [Double](repeating: 0, count: rep.pixelsHigh)
var kinds: [Character] = []
for y in 0..<rep.pixelsHigh {
  var vals: [Double] = []; for x in stride(from: x0, to: x1, by: 1) { vals.append(lum(x, y)) }
  let sorted = vals.sorted(), base = sorted[sorted.count * 3 / 4]
  let ink = vals.filter { $0 < base - 0.12 }.count
  let rule = vals.filter { $0 < 0.72 }.count
  bg[y] = base
  kinds.append(Double(rule) > 0.9 * Double(vals.count) ? "R" : ink > 0 ? "T" : ".")
}
var y = 0, last = -1
while y < kinds.count {
  let k = kinds[y]; var e = y; while e + 1 < kinds.count && kinds[e + 1] == k { e += 1 }
  if k != "." { print("\(k) \(y)-\(e)" + (last >= 0 ? " gap \(y - last - 1)" : "")); last = e }
  y = e + 1
}
