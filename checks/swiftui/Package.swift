// swift-tools-version: 6.0
// Compiles every Cunctum UI component and checks how it is drawn.
// Build first: forma build --target apple --out dist/apple examples/cunctum
import PackageDescription

let package = Package(
    name: "Check",
    platforms: [.iOS(.v17), .macOS(.v14)],
    dependencies: [.package(path: "../../dist/apple")],
    targets: [.executableTarget(name: "Check", dependencies: [.product(name: "Cunctum", package: "apple")])]
)
