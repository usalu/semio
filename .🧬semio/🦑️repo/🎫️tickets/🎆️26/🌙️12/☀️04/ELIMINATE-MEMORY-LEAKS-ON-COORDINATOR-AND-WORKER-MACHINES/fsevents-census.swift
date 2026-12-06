/// 🧮 Subscribes to FSEvents on $3 (default /) for $1 seconds (default 60) and prints the event count per path prefix of $2 components (default 4), largest first.
import CoreServices
import Foundation
let seconds = CommandLine.arguments.count > 1 ? Double(CommandLine.arguments[1])! : 60
let depth = CommandLine.arguments.count > 2 ? Int(CommandLine.arguments[2])! : 4
var counts: [String: Int] = [:]
var total = 0
let callback: FSEventStreamCallback = { _, _, n, paths, _, _ in
  let list = unsafeBitCast(paths, to: NSArray.self) as! [String]
  for p in list.prefix(n) { total += 1; counts[p.split(separator: "/").prefix(depth).joined(separator: "/"), default: 0] += 1 }
}
let stream = FSEventStreamCreate(nil, callback, nil, [CommandLine.arguments.count > 3 ? CommandLine.arguments[3] : "/"] as CFArray, FSEventStreamEventId(kFSEventStreamEventIdSinceNow), 0.5, FSEventStreamCreateFlags(kFSEventStreamCreateFlagUseCFTypes | kFSEventStreamCreateFlagFileEvents | kFSEventStreamCreateFlagNoDefer))!
FSEventStreamSetDispatchQueue(stream, DispatchQueue.main)
FSEventStreamStart(stream)
DispatchQueue.main.asyncAfter(deadline: .now() + seconds) {
  FSEventStreamStop(stream); FSEventStreamInvalidate(stream)
  print("total \(total) events in \(Int(seconds)) s")
  for (k, v) in counts.sorted(by: { $0.value > $1.value }).prefix(25) { print(v, "/" + k) }
  exit(0)
}
dispatchMain()
