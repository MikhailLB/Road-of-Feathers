import AudioToolbox
import UIKit
import UserNotifications

enum Feedback {
    private static let impact = UIImpactFeedbackGenerator(style: .light)
    private static let notify = UINotificationFeedbackGenerator()

    static func tap(_ app: AppState) {
        if app.soundOn { AudioServicesPlaySystemSound(1104) }
        if app.hapticsOn { impact.impactOccurred() }
    }

    static func step(_ app: AppState) {
        if app.hapticsOn { impact.impactOccurred(intensity: 0.6) }
        if app.soundOn { AudioServicesPlaySystemSound(1105) }
    }

    static func error(_ app: AppState) {
        if app.soundOn { AudioServicesPlaySystemSound(1053) }
        if app.hapticsOn { notify.notificationOccurred(.error) }
    }

    static func success(_ app: AppState) {
        if app.soundOn { AudioServicesPlaySystemSound(1025) }
        if app.hapticsOn { notify.notificationOccurred(.success) }
    }
}

enum Reminders {
    private static let id = "rof.daily.trail"
    private static var center: UNUserNotificationCenter { .current() }

    static func request(_ completion: @escaping (Bool) -> Void) {
        center.requestAuthorization(options: [.alert, .sound, .badge]) { granted, _ in
            DispatchQueue.main.async { completion(granted) }
        }
    }

    static func schedule() {
        let content = UNMutableNotificationContent()
        content.title = Core.text(TX.appName)
        content.body = Core.text(326)
        content.sound = .default
        var time = DateComponents()
        time.hour = Core.constant(.reminderHour)
        let trigger = UNCalendarNotificationTrigger(dateMatching: time, repeats: true)
        center.removePendingNotificationRequests(withIdentifiers: [id])
        center.add(UNNotificationRequest(identifier: id, content: content, trigger: trigger))
    }

    static func cancel() {
        center.removePendingNotificationRequests(withIdentifiers: [id])
    }
}
