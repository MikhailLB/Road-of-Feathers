import SwiftUI

struct LoadingView: View {
    @EnvironmentObject var app: AppState
    @State private var progress: CGFloat = 0

    var body: some View {
        GeometryReader { geo in
            let s = Layout.scale(geo.size)
            ZStack {
                ScreenBackground(portrait: "loading_vertical", landscape: "loading_horizontal")
                VStack(spacing: 18 * s) {
                    Spacer()
                    Image("game_logo")
                        .resizable()
                        .scaledToFit()
                        .frame(width: min(geo.size.width * 0.8, 420 * s))
                    Spacer()
                    ZStack(alignment: .leading) {
                        Capsule().fill(Color.bark.opacity(0.8))
                        Capsule()
                            .fill(LinearGradient(colors: [.gold, Color(hex: "F39C1F")], startPoint: .top, endPoint: .bottom))
                            .frame(width: max(0, (min(geo.size.width * 0.7, 420 * s) - 8) * progress))
                            .padding(4)
                    }
                    .frame(width: min(geo.size.width * 0.7, 420 * s), height: 26 * s)
                    .overlay(Capsule().stroke(Color.cream, lineWidth: 2))
                    Text(app.t(TX.loading))
                        .gameFont(15 * s)
                        .multilineTextAlignment(.center)
                        .padding(.horizontal, 24)
                    Spacer().frame(height: geo.size.height * 0.08)
                }
                .frame(maxWidth: .infinity)
            }
        }
        .onAppear {
            app.boot()
            withAnimation(.easeInOut(duration: 1.6)) { progress = 1 }
            DispatchQueue.main.asyncAfter(deadline: .now() + 1.8) { app.afterLoading() }
        }
    }
}

struct AgeGateView: View {
    @EnvironmentObject var app: AppState
    private let currentYear = Calendar.current.component(.year, from: Date())
    @State private var year = Calendar.current.component(.year, from: Date()) - 25

    var body: some View {
        GeometryReader { geo in
            let s = Layout.scale(geo.size)
            ZStack {
                ScreenBackground(portrait: "loading_vertical", landscape: "loading_horizontal")
                Color.black.opacity(0.35).ignoresSafeArea()
                ScrollView(showsIndicators: false) {
                    VStack(spacing: 16 * s) {
                        Image("game_logo")
                            .resizable()
                            .scaledToFit()
                            .frame(width: 200 * s)
                        WoodPanel(padding: 20 * s) {
                            VStack(spacing: 14 * s) {
                                MatureBadge(text: "18+", size: 22 * s)
                                Text(app.t(TX.ageTitle))
                                    .gameFont(20 * s)
                                    .multilineTextAlignment(.center)
                                Text(app.t(TX.ageBody))
                                    .font(.system(size: 15 * s, weight: .semibold, design: .rounded))
                                    .foregroundColor(.cream)
                                    .multilineTextAlignment(.center)
                                Text(app.t(TX.ageSelect))
                                    .gameFont(16 * s)
                                Picker(app.t(TX.birthYear), selection: $year) {
                                    ForEach((Core.constant(.minBirthYear)...currentYear).reversed(), id: \.self) { y in
                                        Text(String(y))
                                            .font(.system(size: 22 * s, weight: .bold, design: .rounded))
                                            .tag(y)
                                    }
                                }
                                .pickerStyle(.wheel)
                                .frame(height: 140 * s)
                                .background(RoundedRectangle(cornerRadius: 14).fill(Color.cream))
                            }
                        }
                        .frame(maxWidth: 520 * s)
                        WoodButton(title: app.t(TX.ageConfirm), icon: "checkmark.seal.fill", width: min(300 * s, geo.size.width * 0.85)) {
                            if Core.submitAge(birthYear: year, currentYear: currentYear) {
                                app.afterLoading()
                            } else {
                                Feedback.error(app)
                                app.go(.denied)
                            }
                        }
                    }
                    .padding(.horizontal, 20)
                    .padding(.vertical, 30 * s)
                    .frame(minHeight: geo.size.height)
                    .frame(maxWidth: .infinity)
                }
            }
        }
    }
}

struct AgeDeniedView: View {
    @EnvironmentObject var app: AppState

    var body: some View {
        GeometryReader { geo in
            let s = Layout.scale(geo.size)
            ZStack {
                ScreenBackground(portrait: "loading_vertical", landscape: "loading_horizontal")
                Color.black.opacity(0.55).ignoresSafeArea()
                WoodPanel(padding: 24 * s) {
                    VStack(spacing: 16 * s) {
                        Image(systemName: "hand.raised.fill")
                            .font(.system(size: 54 * s))
                            .foregroundColor(.cream)
                        MatureBadge(text: "18+", size: 20 * s)
                        Text(app.t(TX.ageDenied))
                            .gameFont(22 * s)
                            .multilineTextAlignment(.center)
                        Text(app.t(TX.ageDeniedBody))
                            .font(.system(size: 15 * s, weight: .semibold, design: .rounded))
                            .foregroundColor(.cream)
                            .multilineTextAlignment(.center)
                    }
                }
                .frame(maxWidth: 480 * s)
                .padding(24)
            }
        }
    }
}

struct NotificationPromptView: View {
    @EnvironmentObject var app: AppState

    var body: some View {
        GeometryReader { geo in
            let s = Layout.scale(geo.size)
            ZStack {
                ScreenBackground(portrait: "loading_vertical", landscape: "loading_horizontal")
                Color.black.opacity(0.25).ignoresSafeArea()
                VStack(spacing: 18 * s) {
                    Spacer()
                    Image("chicken_asset")
                        .resizable()
                        .scaledToFit()
                        .frame(width: 120 * s)
                    WoodPanel(padding: 22 * s) {
                        VStack(spacing: 12 * s) {
                            Image(systemName: "bell.badge.fill")
                                .font(.system(size: 40 * s))
                                .foregroundColor(.gold)
                                .shadow(color: .bark, radius: 0, x: 0, y: 2)
                            Text(app.t(TX.notifTitle))
                                .gameFont(22 * s)
                                .multilineTextAlignment(.center)
                            Text(app.t(TX.notifBody))
                                .font(.system(size: 15 * s, weight: .semibold, design: .rounded))
                                .foregroundColor(.cream)
                                .multilineTextAlignment(.center)
                        }
                    }
                    .frame(maxWidth: 520 * s)
                    WoodButton(title: app.t(TX.notifAllow), icon: "bell.fill", width: min(320 * s, geo.size.width * 0.86)) {
                        Core.set(.notificationPromptShown, 1)
                        app.setReminders(true)
                        app.go(.menu)
                    }
                    Button {
                        Core.set(.notificationPromptShown, 1)
                        app.go(.menu)
                    } label: {
                        Text(app.t(TX.notifLater)).gameFont(16 * s)
                    }
                    Spacer()
                }
                .padding(.horizontal, 20)
                .frame(maxWidth: .infinity)
            }
        }
    }
}

struct MenuView: View {
    @EnvironmentObject var app: AppState

    var body: some View {
        GeometryReader { geo in
            let s = Layout.scale(geo.size)
            let wide = Layout.isWide(geo.size)
            let buttonWidth = min(280 * s, geo.size.width * 0.78, geo.size.height * (wide ? 0.8 : 0.52) / 6 * WoodButton.aspect)
            ZStack {
                ScreenBackground(portrait: "loading_vertical", landscape: "loading_horizontal")
                LinearGradient(colors: [.clear, .black.opacity(0.35)], startPoint: .top, endPoint: .bottom)
                    .ignoresSafeArea()
                VStack(spacing: 0) {
                    HStack {
                        MatureBadge(text: app.t(TX.mature), size: 13 * s)
                        Spacer()
                        SoundButton(size: 52 * s)
                    }
                    .padding(.horizontal, 16 * s)
                    .padding(.top, 8 * s)

                    if wide {
                        HStack(spacing: 30 * s) {
                            header(s: s, width: geo.size.width * 0.38)
                            buttons(width: buttonWidth, s: s)
                        }
                        .frame(maxHeight: .infinity)
                    } else {
                        Spacer(minLength: 0)
                        header(s: s, width: min(geo.size.width * 0.78, 400 * s))
                        Spacer(minLength: 10 * s)
                        buttons(width: buttonWidth, s: s)
                        Spacer(minLength: 16 * s)
                    }
                }
            }
        }
    }

    private func header(s: CGFloat, width: CGFloat) -> some View {
        VStack(spacing: 10 * s) {
            Image("game_logo")
                .resizable()
                .scaledToFit()
                .frame(width: width)
            Text(app.t(TX.tagline))
                .gameFont(16 * s)
                .multilineTextAlignment(.center)
            if let o = app.overview {
                HStack(spacing: 10 * s) {
                    CounterPill(image: nil, symbol: "star.fill", text: "\(o.totalStars)/\(o.maxStars)", height: 38 * s)
                    CounterPill(image: "feather_asset", text: "\(o.feathers)", height: 38 * s)
                }
                Text("\(app.t(TX.rank)): \(o.rank)")
                    .gameFont(14 * s)
            }
        }
    }

    private func buttons(width: CGFloat, s: CGFloat) -> some View {
        VStack(spacing: 4 * s) {
            WoodButton(title: app.t(TX.play), icon: "play.fill", width: width) {
                if let next = app.nextLevelToPlay {
                    app.startLevel(next)
                } else {
                    app.go(.levels)
                }
            }
            WoodButton(title: app.t(TX.levels), icon: "list.bullet", width: width) { app.go(.levels) }
            WoodButton(title: app.t(TX.daily), icon: "calendar", width: width) { app.go(.daily) }
            WoodButton(title: app.t(TX.cellar), icon: "wineglass.fill", width: width) { app.go(.cellar) }
            WoodButton(title: app.t(TX.almanac), icon: "book.closed.fill", width: width) { app.go(.almanac) }
            WoodButton(title: app.t(TX.settings), icon: "gearshape.fill", width: width) { app.go(.settings) }
        }
    }
}
