import SwiftUI

extension Color {
    init(hex: String) {
        let v = UInt64(hex.trimmingCharacters(in: CharacterSet(charactersIn: "#")), radix: 16) ?? 0
        self.init(
            red: Double((v >> 16) & 0xFF) / 255,
            green: Double((v >> 8) & 0xFF) / 255,
            blue: Double(v & 0xFF) / 255
        )
    }

    static let cream = Color(hex: "FFF3D6")
    static let bark = Color(hex: "4A2108")
    static let plank = Color(hex: "B8621E")
    static let plankDark = Color(hex: "7A3A10")
    static let gold = Color(hex: "FFD54A")
}

enum Layout {
    /// UI scale relative to a 390x844 phone, clamped so iPad screens get larger but not huge controls.
    static func scale(_ size: CGSize) -> CGFloat {
        let s = min(size.width / 390, size.height / 760)
        return min(max(s, 0.78), 1.75)
    }

    static func isWide(_ size: CGSize) -> Bool { size.width > size.height * 1.05 }
}

struct GameFont: ViewModifier {
    let size: CGFloat
    var color: Color = .cream

    func body(content: Content) -> some View {
        content
            .font(.system(size: size, weight: .heavy, design: .rounded))
            .foregroundColor(color)
            .shadow(color: .bark.opacity(color == .cream ? 0.9 : 0), radius: 0, x: 0, y: size * 0.08)
    }
}

extension View {
    func gameFont(_ size: CGFloat, color: Color = .cream) -> some View {
        modifier(GameFont(size: size, color: color))
    }
}

struct ScreenBackground: View {
    let portrait: String
    var landscape: String?

    var body: some View {
        GeometryReader { geo in
            let name = Layout.isWide(geo.size) ? (landscape ?? portrait) : portrait
            Image(name)
                .resizable()
                .scaledToFill()
                .frame(width: geo.size.width, height: geo.size.height)
                .clipped()
        }
        .ignoresSafeArea()
    }
}

struct WoodButton: View {
    static let aspect: CGFloat = 226.0 / 79.0

    @EnvironmentObject var app: AppState
    let title: String
    var icon: String?
    var width: CGFloat = 260
    var enabled = true
    let action: () -> Void

    var body: some View {
        Button {
            guard enabled else { return }
            Feedback.tap(app)
            action()
        } label: {
            ZStack {
                Image("level_frame_button")
                    .resizable()
                    .frame(width: width, height: width / WoodButton.aspect)
                HStack(spacing: width * 0.03) {
                    if let icon {
                        Image(systemName: icon)
                            .font(.system(size: width * 0.085, weight: .black))
                            .foregroundColor(.cream)
                    }
                    Text(title)
                        .gameFont(width * 0.095)
                        .lineLimit(1)
                        .minimumScaleFactor(0.45)
                }
                .padding(.horizontal, width * 0.1)
                .offset(y: -width * 0.012)
            }
            .frame(width: width, height: width / WoodButton.aspect)
            .opacity(enabled ? 1 : 0.5)
        }
        .buttonStyle(PressStyle())
    }
}

struct IconButton: View {
    @EnvironmentObject var app: AppState
    let icon: String
    var size: CGFloat = 56
    var badge: String?
    let action: () -> Void

    var body: some View {
        Button {
            Feedback.tap(app)
            action()
        } label: {
            ZStack(alignment: .topTrailing) {
                ZStack {
                    Image("level_button").resizable().scaledToFit()
                    Image(systemName: icon)
                        .font(.system(size: size * 0.38, weight: .black))
                        .foregroundColor(.cream)
                        .shadow(color: .bark, radius: 0, x: 0, y: 2)
                }
                .frame(width: size, height: size)
                if let badge {
                    Text(badge)
                        .font(.system(size: size * 0.24, weight: .black, design: .rounded))
                        .foregroundColor(.bark)
                        .padding(.horizontal, size * 0.08)
                        .background(Capsule().fill(Color.gold))
                        .offset(x: size * 0.08, y: -size * 0.08)
                }
            }
        }
        .buttonStyle(PressStyle())
    }
}

struct SoundButton: View {
    @EnvironmentObject var app: AppState
    var size: CGFloat = 56

    var body: some View {
        Button { app.toggleSound() } label: {
            Image(app.soundOn ? "btn_sound_on" : "btn_sound_off")
                .resizable()
                .scaledToFit()
                .frame(width: size, height: size)
        }
        .buttonStyle(PressStyle())
    }
}

struct PressStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .scaleEffect(configuration.isPressed ? 0.93 : 1)
            .animation(.spring(response: 0.25, dampingFraction: 0.6), value: configuration.isPressed)
    }
}

struct WoodPanel<Content: View>: View {
    var padding: CGFloat = 16
    @ViewBuilder let content: Content

    var body: some View {
        content
            .padding(padding)
            .frame(maxWidth: .infinity)
            .background(
                RoundedRectangle(cornerRadius: 22, style: .continuous)
                    .fill(LinearGradient(colors: [Color(hex: "C9752C"), Color(hex: "94480F")], startPoint: .top, endPoint: .bottom))
                    .overlay(
                        RoundedRectangle(cornerRadius: 22, style: .continuous)
                            .stroke(Color(hex: "FFD9A0").opacity(0.6), lineWidth: 2)
                            .padding(4)
                    )
                    .overlay(
                        RoundedRectangle(cornerRadius: 22, style: .continuous)
                            .stroke(Color.bark, lineWidth: 3)
                    )
                    .shadow(color: .black.opacity(0.35), radius: 8, x: 0, y: 5)
            )
    }
}

struct CounterPill: View {
    let image: String?
    var symbol: String?
    let text: String
    var height: CGFloat = 44

    var body: some View {
        ZStack {
            Image("feather_counter_button")
                .resizable()
                .frame(width: height * 2.6, height: height)
            HStack(spacing: height * 0.12) {
                if let image {
                    Image(image).resizable().scaledToFit().frame(height: height * 0.6)
                } else if let symbol {
                    Image(systemName: symbol)
                        .font(.system(size: height * 0.34, weight: .black))
                        .foregroundColor(.gold)
                }
                Text(text)
                    .font(.system(size: height * 0.36, weight: .heavy, design: .rounded))
                    .foregroundColor(.cream)
                    .lineLimit(1)
                    .minimumScaleFactor(0.5)
            }
            .padding(.horizontal, height * 0.3)
        }
        .frame(width: height * 2.6, height: height)
    }
}

struct StarRow: View {
    let stars: Int
    var size: CGFloat = 16

    var body: some View {
        HStack(spacing: size * 0.15) {
            ForEach(0..<3, id: \.self) { i in
                Image(systemName: i < stars ? "star.fill" : "star")
                    .font(.system(size: size, weight: .black))
                    .foregroundColor(i < stars ? .gold : .cream.opacity(0.55))
                    .shadow(color: .bark, radius: 0, x: 0, y: 1.5)
            }
        }
    }
}

struct TopBar: View {
    @EnvironmentObject var app: AppState
    let title: String
    let scale: CGFloat
    var back: Screen = .menu

    var body: some View {
        HStack(spacing: 10 * scale) {
            IconButton(icon: "arrow.left", size: 52 * scale) { app.go(back) }
            Spacer(minLength: 0)
            Text(title)
                .gameFont(22 * scale)
                .lineLimit(2)
                .multilineTextAlignment(.center)
                .minimumScaleFactor(0.6)
            Spacer(minLength: 0)
            SoundButton(size: 52 * scale)
        }
        .padding(.horizontal, 16 * scale)
        .padding(.top, 8 * scale)
    }
}

struct ToastView: View {
    let text: String

    var body: some View {
        Text(text)
            .font(.system(size: 16, weight: .bold, design: .rounded))
            .foregroundColor(.cream)
            .multilineTextAlignment(.center)
            .padding(.horizontal, 18)
            .padding(.vertical, 12)
            .background(Capsule().fill(Color.bark.opacity(0.92)))
            .overlay(Capsule().stroke(Color.gold, lineWidth: 2))
            .padding(.horizontal, 24)
            .shadow(radius: 6)
    }
}

struct MatureBadge: View {
    let text: String
    var size: CGFloat = 14

    var body: some View {
        Text(text)
            .font(.system(size: size, weight: .black, design: .rounded))
            .foregroundColor(.white)
            .padding(.horizontal, size * 0.8)
            .padding(.vertical, size * 0.35)
            .background(Capsule().fill(Color(hex: "B3261E")))
            .overlay(Capsule().stroke(Color.cream, lineWidth: 1.5))
    }
}
