import SwiftUI

struct AlmanacView: View {
    @EnvironmentObject var app: AppState

    private let legend: [(String, UInt32, UInt32)] = [
        ("feather_asset", TX.featherName, TX.featherDesc),
        ("finish_house_asset", TX.finishName, TX.finishDesc),
        ("stone_asset", TX.stoneName, TX.stoneDesc),
        ("flower_asset", TX.flowerName, TX.flowerDesc),
        ("barrier_asset", TX.thornName, TX.thornDesc),
        ("tree_asset", TX.logName, TX.logDesc),
        ("feather_asset", TX.orderName, TX.orderDesc),
    ]

    var body: some View {
        GeometryReader { geo in
            let s = Layout.scale(geo.size)
            ZStack {
                ScreenBackground(portrait: "levels_background")
                VStack(spacing: 8 * s) {
                    TopBar(title: app.t(TX.almanac), scale: s)
                    ScrollView(showsIndicators: false) {
                        VStack(spacing: 14 * s) {
                            WoodPanel(padding: 16 * s) {
                                VStack(spacing: 8 * s) {
                                    Text(app.t(TX.howToPlay)).gameFont(19 * s)
                                    Text(app.t(TX.howToPlayBody))
                                        .font(.system(size: 14 * s, weight: .semibold, design: .rounded))
                                        .foregroundColor(.cream)
                                        .multilineTextAlignment(.center)
                                }
                            }
                            WoodPanel(padding: 16 * s) {
                                VStack(alignment: .leading, spacing: 12 * s) {
                                    Text(app.t(TX.almanacTitle)).gameFont(19 * s).frame(maxWidth: .infinity)
                                    ForEach(Array(legend.enumerated()), id: \.offset) { _, entry in
                                        HStack(alignment: .top, spacing: 12 * s) {
                                            Image(entry.0).resizable().scaledToFit().frame(width: 48 * s, height: 48 * s)
                                            VStack(alignment: .leading, spacing: 3 * s) {
                                                Text(app.t(entry.1)).font(.system(size: 15 * s, weight: .heavy, design: .rounded)).foregroundColor(.gold)
                                                Text(app.t(entry.2)).font(.system(size: 13 * s, weight: .medium, design: .rounded)).foregroundColor(.cream)
                                                    .fixedSize(horizontal: false, vertical: true)
                                            }
                                            Spacer(minLength: 0)
                                        }
                                    }
                                }
                            }
                            if let o = app.overview {
                                WoodPanel(padding: 16 * s) {
                                    VStack(spacing: 8 * s) {
                                        stat(app.t(TX.levelsCleared), "\(o.cleared)/\(o.levels.count)", s)
                                        stat(app.t(TX.totalStars), "\(o.totalStars)/\(o.maxStars)", s)
                                        stat(app.t(TX.totalScore), "\(o.totalScore)", s)
                                        stat(app.t(TX.feathers), "\(o.feathers)", s)
                                        stat(app.t(TX.streak), "\(o.streak)", s)
                                        stat(app.t(TX.rank), o.rank, s)
                                        stat(app.t(TX.collection), "\(o.cellar.filter(\.unlocked).count)/\(o.cellar.count)", s)
                                    }
                                }
                                WoodPanel(padding: 16 * s) {
                                    VStack(spacing: 8 * s) {
                                        Text(app.t(TX.integrityTitle)).gameFont(18 * s)
                                        integrity(app.t(TX.deviceIntegrity), o.integrity.device, s)
                                        integrity(app.t(TX.saveIntegrity), o.integrity.save, s)
                                        integrity(app.t(TX.sessionIntegrity), o.integrity.session, s)
                                    }
                                }
                            }
                        }
                        .padding(.horizontal, 16 * s)
                        .padding(.bottom, 24 * s)
                        .frame(maxWidth: 720 * s)
                        .frame(maxWidth: .infinity)
                    }
                }
            }
        }
    }

    private func stat(_ title: String, _ value: String, _ s: CGFloat) -> some View {
        HStack {
            Text(title).font(.system(size: 14 * s, weight: .bold, design: .rounded)).foregroundColor(.cream)
            Spacer()
            Text(value).font(.system(size: 15 * s, weight: .heavy, design: .rounded)).foregroundColor(.gold)
        }
    }

    private func integrity(_ title: String, _ ok: Bool, _ s: CGFloat) -> some View {
        HStack {
            Image(systemName: ok ? "checkmark.shield.fill" : "exclamationmark.shield.fill")
                .foregroundColor(ok ? Color(hex: "7CDB6B") : Color(hex: "FF6B5B"))
            Text(title).font(.system(size: 14 * s, weight: .bold, design: .rounded)).foregroundColor(.cream)
            Spacer()
            Text(app.t(ok ? TX.verified : TX.tampered))
                .font(.system(size: 12 * s, weight: .heavy, design: .rounded))
                .foregroundColor(ok ? Color(hex: "7CDB6B") : Color(hex: "FF6B5B"))
        }
    }
}

struct SettingsView: View {
    @EnvironmentObject var app: AppState
    @Environment(\.openURL) private var openURL
    @State private var confirmReset = false

    var body: some View {
        GeometryReader { geo in
            let s = Layout.scale(geo.size)
            ZStack {
                ScreenBackground(portrait: "levels_background")
                VStack(spacing: 8 * s) {
                    TopBar(title: app.t(TX.settingsTitle), scale: s)
                    ScrollView(showsIndicators: false) {
                        VStack(spacing: 14 * s) {
                            WoodPanel(padding: 16 * s) {
                                VStack(spacing: 10 * s) {
                                    Text(app.t(TX.language)).gameFont(17 * s)
                                    LazyVGrid(columns: [GridItem(.flexible()), GridItem(.flexible())], spacing: 10 * s) {
                                        ForEach(0..<TX.languageNames.count, id: \.self) { i in
                                            Button {
                                                Feedback.tap(app)
                                                app.setLanguage(i)
                                            } label: {
                                                Text(app.t(TX.languageNames[i]))
                                                    .font(.system(size: 15 * s, weight: .heavy, design: .rounded))
                                                    .foregroundColor(app.language == i ? .bark : .cream)
                                                    .frame(maxWidth: .infinity)
                                                    .padding(.vertical, 10 * s)
                                                    .background(Capsule().fill(app.language == i ? Color.gold : Color.plankDark))
                                                    .overlay(Capsule().stroke(Color.cream.opacity(0.7), lineWidth: 1.5))
                                            }
                                        }
                                    }
                                }
                            }
                            WoodPanel(padding: 16 * s) {
                                VStack(spacing: 12 * s) {
                                    toggle(app.t(TX.sound), "speaker.wave.2.fill", app.soundOn, s) { app.toggleSound() }
                                    toggle(app.t(TX.haptics), "iphone.radiowaves.left.and.right", app.hapticsOn, s) { app.toggleHaptics() }
                                    toggle(app.t(TX.reminders), "bell.fill", app.remindersOn, s) { app.setReminders(!app.remindersOn) }
                                }
                            }
                            WoodPanel(padding: 10 * s) {
                                VStack(spacing: 0) {
                                    WoodButton(title: app.t(TX.privacy), icon: "hand.raised.fill", width: 290 * s) { open(.privacy) }
                                    WoodButton(title: app.t(TX.support), icon: "questionmark.circle.fill", width: 290 * s) { open(.support) }
                                    WoodButton(title: app.t(TX.rate), icon: "star.fill", width: 290 * s) { open(.appStore) }
                                    WoodButton(title: app.t(TX.reset), icon: "arrow.counterclockwise", width: 290 * s) { confirmReset = true }
                                }
                            }
                            WoodPanel(padding: 16 * s) {
                                VStack(spacing: 8 * s) {
                                    MatureBadge(text: "18+", size: 14 * s)
                                    Text(app.t(TX.legalTitle)).gameFont(16 * s).multilineTextAlignment(.center)
                                    Text(app.t(TX.legalBody))
                                        .font(.system(size: 13 * s, weight: .semibold, design: .rounded))
                                        .foregroundColor(.cream)
                                        .multilineTextAlignment(.center)
                                    Text("\(app.t(TX.version)) \(app.overview?.version ?? "")")
                                        .font(.system(size: 12 * s, weight: .bold, design: .rounded))
                                        .foregroundColor(.cream.opacity(0.75))
                                }
                            }
                        }
                        .padding(.horizontal, 16 * s)
                        .padding(.bottom, 24 * s)
                        .frame(maxWidth: 620 * s)
                        .frame(maxWidth: .infinity)
                    }
                }
            }
        }
        .alert(app.t(TX.resetQuestion), isPresented: $confirmReset) {
            Button(app.t(TX.resetConfirm), role: .destructive) {
                Core.resetProgress()
                app.syncSettings()
                app.refresh()
            }
            Button(app.t(TX.cancel), role: .cancel) {}
        }
    }

    private func open(_ link: Core.Link) {
        if let url = Core.url(link) { openURL(url) }
    }

    private func toggle(_ title: String, _ icon: String, _ on: Bool, _ s: CGFloat, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            HStack(spacing: 12 * s) {
                Image(systemName: icon)
                    .font(.system(size: 18 * s, weight: .bold))
                    .foregroundColor(.gold)
                    .frame(width: 28 * s)
                Text(title)
                    .font(.system(size: 15 * s, weight: .heavy, design: .rounded))
                    .foregroundColor(.cream)
                    .lineLimit(1)
                    .minimumScaleFactor(0.6)
                Spacer()
                ZStack(alignment: on ? .trailing : .leading) {
                    Capsule().fill(on ? Color(hex: "6CC24A") : Color.bark.opacity(0.7)).frame(width: 54 * s, height: 30 * s)
                    Circle().fill(Color.cream).frame(width: 24 * s, height: 24 * s).padding(3 * s)
                }
                .overlay(Capsule().stroke(Color.cream.opacity(0.6), lineWidth: 1.5))
                .animation(.easeInOut(duration: 0.2), value: on)
            }
        }
        .buttonStyle(.plain)
    }
}
