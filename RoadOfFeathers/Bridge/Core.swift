import Foundation

/// Thin wrapper over the Rust core. All text, links, constants and game rules live in Rust.
enum Core {
    private static let saveKey = "rof.vault"

    enum Setting: UInt32 {
        case language = 1, sound, haptics, reminders, notificationPromptShown, equipped
    }

    enum Link: UInt32 {
        case privacy = 1, support, appStore
    }

    enum Constant: UInt32 {
        case gridSize = 1, totalLevels, minBirthYear, minAge, reminderHour, levelsPerChapter, chapterCount
    }

    static let dailyIndex = -1

    private static func take(_ ptr: UnsafeMutablePointer<CChar>?) -> String {
        guard let ptr else { return "" }
        defer { rof_free(ptr) }
        return String(cString: ptr)
    }

    private static func decode<T: Decodable>(_ ptr: UnsafeMutablePointer<CChar>?) -> T? {
        try? JSONDecoder().decode(T.self, from: Data(take(ptr).utf8))
    }

    /// 0 = fresh start, 1 = save loaded, 2 = tampered save discarded.
    @discardableResult
    static func boot() -> Int32 {
        let blob = UserDefaults.standard.string(forKey: saveKey) ?? ""
        let status = blob.withCString { rof_init($0) }
        if status == 2 { save() }
        return status
    }

    static func save() {
        UserDefaults.standard.set(take(rof_export_save()), forKey: saveKey)
    }

    static func text(_ id: UInt32) -> String { take(rof_text(id)) }

    static func url(_ link: Link) -> URL? { URL(string: take(rof_link(link.rawValue))) }

    static func constant(_ c: Constant) -> Int { Int(rof_const(c.rawValue)) }

    static func cellCenter(x: Int, y: Int) -> CGPoint {
        CGPoint(x: rof_geometry(0, UInt32(x)), y: rof_geometry(1, UInt32(y)))
    }

    static var cellSize: CGFloat { CGFloat(rof_geometry(2, 0)) }

    static func get(_ s: Setting) -> Int { Int(rof_get(s.rawValue)) }

    @discardableResult
    static func set(_ s: Setting, _ value: Int) -> Bool {
        let ok = rof_set(s.rawValue, Int32(value)) == 1
        save()
        return ok
    }

    static var ageVerified: Bool { rof_age_verified() == 1 }

    static func submitAge(birthYear: Int, currentYear: Int) -> Bool {
        let ok = rof_age_submit(UInt32(birthYear), UInt32(currentYear)) == 1
        if ok { save() }
        return ok
    }

    static func resetProgress() {
        rof_reset_progress()
        save()
    }

    static var today: UInt64 {
        let seconds = Date().timeIntervalSince1970 + Double(TimeZone.current.secondsFromGMT())
        return UInt64(max(0, seconds / 86_400))
    }

    static func begin(level index: Int) -> Bool { rof_level_begin(Int32(index), today) == 1 }
    static func tap(cell: Int) -> UInt32 { rof_tap(UInt32(cell)) }
    static func undo() { rof_undo() }
    static func clear() { rof_clear() }
    static func hint() -> UInt32 { rof_hint() }

    static func board() -> Board? { decode(rof_board_json()) }
    static func overview() -> Overview? { decode(rof_overview_json(today)) }

    static func submit() -> SubmitResult? {
        let result: SubmitResult? = decode(rof_submit_json())
        save()
        return result
    }
}
