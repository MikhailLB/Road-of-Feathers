import SwiftUI

struct LevelsView: View {
    @EnvironmentObject var app: AppState

    var body: some View {
        GeometryReader { geo in
            let s = Layout.scale(geo.size)
            let columns = Layout.isWide(geo.size) || geo.size.width > 600 ? 6 : 3
            ZStack {
                ScreenBackground(portrait: "levels_background")
                VStack(spacing: 8 * s) {
                    TopBar(title: app.t(TX.levels), scale: s)
                    if let o = app.overview {
                        HStack(spacing: 10 * s) {
                            CounterPill(image: nil, symbol: "star.fill", text: "\(o.totalStars)/\(o.maxStars)", height: 36 * s)
                            CounterPill(image: nil, symbol: "trophy.fill", text: "\(o.totalScore)", height: 36 * s)
                        }
                        ScrollView(showsIndicators: false) {
                            VStack(spacing: 18 * s) {
                                ForEach(Array(o.chapters.enumerated()), id: \.offset) { _, chapter in
                                    chapterSection(chapter, levels: o.levels, columns: columns, s: s)
                                }
                            }
                            .padding(.horizontal, 16 * s)
                            .padding(.bottom, 24 * s)
                            .frame(maxWidth: 900 * s)
                            .frame(maxWidth: .infinity)
                        }
                    }
                }
            }
        }
    }

    private func chapterSection(_ c: ChapterInfo, levels: [LevelInfo], columns: Int, s: CGFloat) -> some View {
        WoodPanel(padding: 14 * s) {
            VStack(spacing: 10 * s) {
                Text(c.name).gameFont(19 * s).multilineTextAlignment(.center)
                Text(c.desc)
                    .font(.system(size: 13 * s, weight: .semibold, design: .rounded))
                    .foregroundColor(.cream.opacity(0.9))
                    .multilineTextAlignment(.center)
                LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 10 * s), count: columns), spacing: 12 * s) {
                    ForEach(levels[c.first..<(c.first + c.count)]) { level in
                        levelButton(level, s: s)
                    }
                }
            }
        }
        .opacity(c.unlocked ? 1 : 0.75)
    }

    private func levelButton(_ level: LevelInfo, s: CGFloat) -> some View {
        Button {
            if level.unlocked {
                Feedback.tap(app)
                app.startLevel(level.index)
            } else {
                Feedback.error(app)
                app.showToast(app.t(TX.lockedLevel))
            }
        } label: {
            VStack(spacing: 4 * s) {
                ZStack {
                    Image("level_button").resizable().scaledToFit()
                    if level.unlocked {
                        Text("\(level.index + 1)").gameFont(28 * s)
                    } else {
                        Image(systemName: "lock.fill")
                            .font(.system(size: 26 * s, weight: .black))
                            .foregroundColor(.cream.opacity(0.85))
                    }
                }
                .frame(width: 74 * s, height: 74 * s)
                .saturation(level.unlocked ? 1 : 0.2)
                StarRow(stars: level.stars, size: 13 * s)
            }
        }
        .buttonStyle(PressStyle())
    }
}

struct DailyView: View {
    @EnvironmentObject var app: AppState

    var body: some View {
        GeometryReader { geo in
            let s = Layout.scale(geo.size)
            ZStack {
                ScreenBackground(portrait: "levels_background")
                VStack(spacing: 12 * s) {
                    TopBar(title: app.t(TX.daily), scale: s)
                    Spacer(minLength: 0)
                    if let o = app.overview {
                        WoodPanel(padding: 22 * s) {
                            VStack(spacing: 14 * s) {
                                Image(systemName: "calendar.badge.clock")
                                    .font(.system(size: 48 * s, weight: .bold))
                                    .foregroundColor(.gold)
                                    .shadow(color: .bark, radius: 0, x: 0, y: 2)
                                Text(app.t(TX.dailyTitle)).gameFont(22 * s).multilineTextAlignment(.center)
                                Text(app.t(TX.dailyBody))
                                    .font(.system(size: 15 * s, weight: .semibold, design: .rounded))
                                    .foregroundColor(.cream)
                                    .multilineTextAlignment(.center)
                                HStack(spacing: 10 * s) {
                                    CounterPill(image: nil, symbol: "number", text: o.dailySeed, height: 38 * s)
                                    CounterPill(image: nil, symbol: "flame.fill", text: "\(o.dailyStreak)", height: 38 * s)
                                }
                                Text("\(app.t(TX.dailySeed)) • \(app.t(TX.dailyStreak))")
                                    .font(.system(size: 12 * s, weight: .bold, design: .rounded))
                                    .foregroundColor(.cream.opacity(0.8))

                                if !o.dailyAvailable {
                                    Label("\(app.t(TX.levelsCleared)): \(o.cleared)/\(o.dailyUnlockNeed)", systemImage: "lock.fill")
                                        .font(.system(size: 16 * s, weight: .heavy, design: .rounded))
                                        .foregroundColor(.cream)
                                } else if o.dailyDone {
                                    Text(app.t(TX.dailyDone)).gameFont(18 * s, color: .gold)
                                    Text(app.t(TX.comeBack))
                                        .font(.system(size: 14 * s, weight: .semibold, design: .rounded))
                                        .foregroundColor(.cream)
                                } else {
                                    WoodButton(title: app.t(TX.dailyStart), icon: "play.fill", width: 290 * s) {
                                        app.startLevel(Core.dailyIndex)
                                    }
                                }
                            }
                        }
                        .frame(maxWidth: 520 * s)
                        .padding(.horizontal, 20 * s)
                    }
                    Spacer(minLength: 0)
                }
            }
        }
    }
}
