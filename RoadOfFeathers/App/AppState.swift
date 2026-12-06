import SwiftUI

enum Screen: Equatable {
    case loading, ageGate, denied, notifications, menu, levels, game, daily, cellar, almanac, settings
}

final class AppState: ObservableObject {
    @Published var screen: Screen = .loading
    @Published private(set) var language = 0
    @Published private(set) var overview: Overview?
    @Published var soundOn = true
    @Published var hapticsOn = true
    @Published var remindersOn = false
    @Published var toast: String?

    private(set) var gameIndex = 0
    private var toastWork: DispatchWorkItem?

    func boot() {
        Core.boot()
        syncSettings()
        refresh()
    }

    func t(_ id: UInt32) -> String {
        _ = language
        return Core.text(id)
    }

    func refresh() {
        overview = Core.overview()
    }

    func syncSettings() {
        language = Core.get(.language)
        soundOn = Core.get(.sound) == 1
        hapticsOn = Core.get(.haptics) == 1
        remindersOn = Core.get(.reminders) == 1
    }

    func go(_ target: Screen) {
        refresh()
        withAnimation(.easeInOut(duration: 0.25)) { screen = target }
    }

    func afterLoading() {
        #if DEBUG
        if let target = UserDefaults.standard.string(forKey: "screen"), Core.ageVerified {
            switch target {
            case "game": startLevel(UserDefaults.standard.integer(forKey: "level"))
            case "daily": go(.daily)
            case "levels": go(.levels)
            case "cellar": go(.cellar)
            case "almanac": go(.almanac)
            case "settings": go(.settings)
            default: go(.menu)
            }
            return
        }
        #endif
        if !Core.ageVerified {
            go(.ageGate)
        } else if Core.get(.notificationPromptShown) == 0 {
            go(.notifications)
        } else {
            go(.menu)
        }
    }

    func startLevel(_ index: Int) {
        guard Core.begin(level: index) else {
            showToast(t(TX.lockedLevel))
            return
        }
        gameIndex = index
        go(.game)
    }

    /// The first unlocked level without stars, or nil when everything is cleared.
    var nextLevelToPlay: Int? {
        overview?.levels.first { $0.unlocked && $0.stars == 0 }?.index
    }

    func setLanguage(_ lang: Int) {
        Core.set(.language, lang)
        syncSettings()
        refresh()
        if remindersOn { Reminders.schedule() }
    }

    func toggleSound() {
        Core.set(.sound, soundOn ? 0 : 1)
        syncSettings()
        Feedback.tap(self)
    }

    func toggleHaptics() {
        Core.set(.haptics, hapticsOn ? 0 : 1)
        syncSettings()
        Feedback.tap(self)
    }

    func setReminders(_ on: Bool) {
        guard on else {
            Core.set(.reminders, 0)
            Reminders.cancel()
            syncSettings()
            return
        }
        Reminders.request { [weak self] granted in
            Core.set(.reminders, granted ? 1 : 0)
            if granted { Reminders.schedule() }
            self?.syncSettings()
        }
    }

    func showToast(_ text: String) {
        toastWork?.cancel()
        withAnimation { toast = text }
        let work = DispatchWorkItem { [weak self] in
            withAnimation { self?.toast = nil }
        }
        toastWork = work
        DispatchQueue.main.asyncAfter(deadline: .now() + 2.2, execute: work)
    }
}
