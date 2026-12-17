import CSculta
import Foundation

public enum ScultaEngine {
    public static func usda(_ source: String) throws -> String {
        var result: UnsafeMutablePointer<CChar>?
        let success = source.utf8CString.withUnsafeBytes {
            sculta_usda($0.bindMemory(to: UInt8.self).baseAddress, $0.count - 1, &result)
        }
        defer { sculta_string_free(result) }
        let text = result.map { String(cString: $0) } ?? "No result from Sculta."
        guard success else { throw NSError(domain: "Sculta", code: 1, userInfo: [NSLocalizedDescriptionKey: text]) }
        return text
    }
}
