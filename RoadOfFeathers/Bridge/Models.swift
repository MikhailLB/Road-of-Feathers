import Foundation

enum Tile: Int {
    case empty = 0, start, finish, stone, flower, thorn, log, feather
}

struct Board: Decodable {
    let index: Int
    let daily: Bool
    let title: String
    let chapter: Int
    let chapterName: String
    let tiles: [Int]
    let order: [Int]
    let path: [Int]
    let collected: Int
    let featherCount: Int
    let shields: Int
    let steps: Int
    let stepLimit: Int
    let par: Int
    let turns: Int
    let turnLimit: Int
    let ordered: Bool
    let finished: Bool
    let hintsLeft: Int
    let hintCell: Int
    let trail: String
    let quote: String

    func tile(_ i: Int) -> Tile { Tile(rawValue: tiles[i]) ?? .empty }
}

struct SubmitResult: Decodable {
    let success: Bool
    let reason: String
    let score: Int?
    let stars: Int?
    let feathers: Int?
    let steps: Int?
    let par: Int?
    let perfect: Bool?
    let dailyBonus: Int?
    let unlocked: [String]?
    let hasNext: Bool?
    let nextIndex: Int?
    let totalScore: Int?
}

struct LevelInfo: Decodable, Identifiable {
    let index: Int
    let stars: Int
    let unlocked: Bool
    let best: Int
    var id: Int { index }
}

struct ChapterInfo: Decodable {
    let name: String
    let desc: String
    let first: Int
    let count: Int
    let unlocked: Bool
}

struct CellarItem: Decodable, Identifiable {
    let index: Int
    let name: String
    let sub: String
    let desc: String
    let needed: Int
    let unlocked: Bool
    let equipped: Bool
    let spirit: Bool
    let color: String
    let trail: String
    var id: Int { index }
}

struct Integrity: Decodable {
    let device: Bool
    let save: Bool
    let session: Bool
}

struct Overview: Decodable {
    let levels: [LevelInfo]
    let chapters: [ChapterInfo]
    let cellar: [CellarItem]
    let totalStars: Int
    let maxStars: Int
    let totalScore: Int
    let feathers: Int
    let cleared: Int
    let rank: String
    let streak: Int
    let dailyAvailable: Bool
    let dailyDone: Bool
    let dailyStreak: Int
    let dailySeed: String
    let dailyUnlockNeed: Int
    let integrity: Integrity
    let version: String
}
