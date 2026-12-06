import SwiftUI

@main
struct RoadOfFeathersApp: App {
    @StateObject private var app = AppState()

    var body: some Scene {
        WindowGroup {
            RootView()
                .environmentObject(app)
                .preferredColorScheme(.light)
        }
    }
}

struct RootView: View {
    @EnvironmentObject var app: AppState

    var body: some View {
        ZStack {
            Color(hex: "3B1C0A").ignoresSafeArea()
            content
                .transition(.opacity)
            if let toast = app.toast {
                VStack {
                    ToastView(text: toast)
                        .padding(.top, 12)
                    Spacer()
                }
                .transition(.move(edge: .top).combined(with: .opacity))
                .allowsHitTesting(false)
            }
        }
        .statusBarHidden(true)
    }

    @ViewBuilder
    private var content: some View {
        switch app.screen {
        case .loading: LoadingView()
        case .ageGate: AgeGateView()
        case .denied: AgeDeniedView()
        case .notifications: NotificationPromptView()
        case .menu: MenuView()
        case .levels: LevelsView()
        case .game: GameView()
        case .daily: DailyView()
        case .cellar: CellarView()
        case .almanac: AlmanacView()
        case .settings: SettingsView()
        }
    }
}
