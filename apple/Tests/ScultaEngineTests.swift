import Testing
import ScultaNative

@Test func scaledBox() throws {
    let usd = try ScultaEngine.usda("units(\"mm\")\nwall = box(1000, 200, 400)")
    #expect(usd.contains("def Mesh \"wall\""))
    #expect(usd.contains("0.5"))
    #expect(usd.contains("faceVertexIndices"))
    #expect(throws: (any Error).self) { try ScultaEngine.usda("wall = not_a_primitive()") }
}

@Test func boxCornerNormalsMatchWinding() throws {
    let usd = try ScultaEngine.usda("cube = box(1, 1, 1)")
    func values(_ field: String) throws -> [Double] {
        let line = try #require(usd.split(separator: "\n").first { $0.contains(" " + field + " = [") })
        let array = try #require(line.split(separator: "=").dropFirst().first?.split(separator: "]").first)
        return array.split { " [(,)".contains($0) }.compactMap { Double($0) }
    }
    let points = try values("points")
    let indices = try values("faceVertexIndices").map(Int.init)
    let normals = try values("normals")
    #expect(usd.contains("interpolation = \"faceVarying\""))
    try #require(indices.count == 36 && normals.count == 108 && points.count == 24)
    func vector(_ values: [Double], _ index: Int) -> SIMD3<Double> {
        SIMD3(values[index * 3], values[index * 3 + 1], values[index * 3 + 2])
    }
    for start in stride(from: 0, to: indices.count, by: 3) {
        let a = vector(points, indices[start])
        let u = vector(points, indices[start + 1]) - a
        let v = vector(points, indices[start + 2]) - a
        let outward = SIMD3(u.y*v.z - u.z*v.y, u.z*v.x - u.x*v.z, u.x*v.y - u.y*v.x)
        for corner in start..<(start + 3) { #expect(vector(normals, corner) == outward) }
    }
}
