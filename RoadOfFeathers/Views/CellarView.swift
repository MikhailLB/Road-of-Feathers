import SwiftUI

struct CellarView: View {
    @EnvironmentObject var app: AppState

    var body: some View {
        GeometryReader { geo in
            let s = Layout.scale(geo.size)
            let columns = geo.size.width > 700 ? 3 : 2
            ZStack {
                ScreenBackground(portrait: "levels_background")
                VStack(spacing: 8 * s) {
                    TopBar(title: app.t(TX.cellar), scale: s)
                    if let o = app.overview {
                        ScrollView(showsIndicators: false) {
                            VStack(spacing: 16 * s) {
                                WoodPanel(padding: 16 * s) {
                                    VStack(spacing: 8 * s) {
                                        MatureBadge(text: "18+", size: 14 * s)
                                        Text(app.t(TX.cellarTitle)).gameFont(19 * s).multilineTextAlignment(.center)
                                        Text(app.t(TX.cellarBody))
                                            .font(.system(size: 13 * s, weight: .semibold, design: .rounded))
                                            .foregroundColor(.cream)
                                            .multilineTextAlignment(.center)
                                        CounterPill(image: nil, symbol: "star.fill", text: "\(o.totalStars)/\(o.maxStars)", height: 36 * s)
                                    }
                                }
                                section(app.t(TX.spirits), items: o.cellar.filter(\.spirit), columns: columns, s: s)
                                section(app.t(TX.tobacco), items: o.cellar.filter { !$0.spirit }, columns: columns, s: s)
                                Text(app.t(TX.cellarDisclaimer))
                                    .font(.system(size: 12 * s, weight: .semibold, design: .rounded))
                                    .foregroundColor(.cream)
                                    .multilineTextAlignment(.center)
                                    .padding(12 * s)
                                    .background(RoundedRectangle(cornerRadius: 12).fill(Color.bark.opacity(0.75)))
                            }
                            .padding(.horizontal, 16 * s)
                            .padding(.bottom, 24 * s)
                            .frame(maxWidth: 960 * s)
                            .frame(maxWidth: .infinity)
                        }
                    }
                }
            }
        }
    }

    private func section(_ title: String, items: [CellarItem], columns: Int, s: CGFloat) -> some View {
        VStack(spacing: 10 * s) {
            Text(title).gameFont(18 * s)
            LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 12 * s), count: columns), spacing: 12 * s) {
                ForEach(items) { item in card(item, s: s) }
            }
        }
    }

    private func card(_ item: CellarItem, s: CGFloat) -> some View {
        VStack(spacing: 6 * s) {
            ZStack {
                Circle()
                    .fill(Color(hex: item.color).opacity(item.unlocked ? 1 : 0.35))
                    .overlay(Circle().stroke(Color.bark, lineWidth: 2.5))
                Image(systemName: item.unlocked ? (item.spirit ? "wineglass.fill" : "smoke.fill") : "lock.fill")
                    .font(.system(size: 24 * s, weight: .bold))
                    .foregroundColor(.bark)
            }
            .frame(width: 54 * s, height: 54 * s)
            Text(item.name)
                .font(.system(size: 14 * s, weight: .heavy, design: .rounded))
                .foregroundColor(.cream)
                .multilineTextAlignment(.center)
                .lineLimit(2)
                .minimumScaleFactor(0.7)
            Text(item.sub)
                .font(.system(size: 11 * s, weight: .bold, design: .rounded))
                .foregroundColor(.gold)
                .multilineTextAlignment(.center)
                .lineLimit(2)
                .minimumScaleFactor(0.7)
            Text(item.unlocked ? item.desc : "\(app.t(TX.requiresStars)): \(item.needed) ★")
                .font(.system(size: 11 * s, weight: .medium, design: .rounded))
                .foregroundColor(.cream.opacity(0.9))
                .multilineTextAlignment(.center)
                .fixedSize(horizontal: false, vertical: true)
            Spacer(minLength: 0)
            if item.unlocked {
                Button {
                    Feedback.tap(app)
                    Core.set(.equipped, item.index)
                    app.refresh()
                } label: {
                    Text(item.equipped ? app.t(TX.equipped) : app.t(TX.equip))
                        .font(.system(size: 12 * s, weight: .heavy, design: .rounded))
                        .foregroundColor(item.equipped ? .bark : .cream)
                        .padding(.horizontal, 12 * s)
                        .padding(.vertical, 6 * s)
                        .background(Capsule().fill(item.equipped ? Color.gold : Color.plankDark))
                        .overlay(Capsule().stroke(Color.cream.opacity(0.7), lineWidth: 1.5))
                }
                .disabled(item.equipped)
                Text(item.trail)
                    .font(.system(size: 10 * s, weight: .bold, design: .rounded))
                    .foregroundColor(Color(hex: item.color))
            } else {
                Text(app.t(TX.locked))
                    .font(.system(size: 12 * s, weight: .heavy, design: .rounded))
                    .foregroundColor(.cream.opacity(0.7))
            }
        }
        .padding(12 * s)
        .frame(maxWidth: .infinity, minHeight: 250 * s)
        .background(
            RoundedRectangle(cornerRadius: 16)
                .fill(LinearGradient(colors: [Color(hex: "8F4513"), Color(hex: "5E2A0B")], startPoint: .top, endPoint: .bottom))
        )
        .overlay(RoundedRectangle(cornerRadius: 16).stroke(item.equipped ? Color.gold : Color.bark, lineWidth: item.equipped ? 3 : 2))
    }
}
