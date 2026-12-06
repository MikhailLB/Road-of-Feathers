import AudioToolbox
import UIKit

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
