// swift-tools-version: 6.0
import Foundation
import PackageDescription

let archive = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
    .appendingPathComponent("target/release/libsculta_apple.a").path
let package = Package(name: "ScultaNative", platforms: [.macOS(.v14)],
    products: [.library(name: "ScultaNative", targets: ["ScultaNative"])],
    targets: [
        .systemLibrary(name: "CSculta", path: "apple/CSculta"),
        .target(name: "ScultaNative", dependencies: ["CSculta"], path: "apple/ScultaNative",
                linkerSettings: [.unsafeFlags([archive])]),
        .testTarget(name: "ScultaNativeTests", dependencies: ["ScultaNative"], path: "apple/Tests")
    ])
