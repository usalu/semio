import Foundation
@main struct Validate {
    static func main() throws {
        let fleet = try JSONDecoder().decode(Fleet.self, from: FileHandle.standardInput.readDataToEndOfFile())
        precondition(fleet.nodes.count > 1 && !fleet.outlets.isEmpty)
        precondition(fleet.outletsByOrigin.values.flatMap { $0 }.count == fleet.outlets.count)
        print("Decoded", fleet.nodes.count, "machines,", fleet.outlets.count, "outlets,", fleet.samples.count, "samples")
    }
}
