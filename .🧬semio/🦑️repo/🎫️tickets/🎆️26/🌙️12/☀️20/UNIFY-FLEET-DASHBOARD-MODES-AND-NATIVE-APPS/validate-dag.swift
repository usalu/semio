import Foundation
@main struct ValidateGraph {
    static func main() throws {
        let data = try JSONDecoder().decode(Codebase.self, from: FileHandle.standardInput.readDataToEndOfFile())
        let packages = data.dag ?? []
        let graph = Codebase.DependencyGraph(packages)
        precondition(!packages.isEmpty && packages.count == graph.packages.count)
        precondition(packages.contains { $0.estimateMs != nil })
        precondition(packages.allSatisfy { item in item.dependencies.allSatisfy { graph.dependents[$0]?.contains(item.id) == true } })
        print("Swift decoded all graph links for", packages.count, "packages")
    }
}
