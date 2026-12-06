import SwiftUI

struct GameView: View {
    @EnvironmentObject var app: AppState
    @State private var board: Board?
    @State private var chickenStep = 0
    @State private var animating = false
    @State private var paused = false
    @State private var result: SubmitResult?
    @State private var dragCell: Int?
    @State private var lastReason: UInt32 = 0

    var body: some View {
        GeometryReader { geo in
            let s = Layout.scale(geo.size)
            let wide = Layout.isWide(geo.size)
            ZStack {
                ScreenBackground(portrait: "game_background")
                if let board {
                    if wide {
                        HStack(spacing: 24 * s) {
                            boardView(board, side: min(geo.size.height * 0.88, geo.size.width * 0.52))
                            VStack(spacing: 14 * s) {
                                topBar(board, s: s)
                                stats(board, s: s)
                                quote(board, s: s)
                                controls(board, s: s, width: min(geo.size.width * 0.36, 340 * s))
                            }
                            .frame(maxWidth: geo.size.width * 0.4)
                        }
                        .padding(.horizontal, 20 * s)
                    } else {
                        VStack(spacing: 10 * s) {
                            topBar(board, s: s)
                            stats(board, s: s)
                            Spacer(minLength: 0)
                            boardView(board, side: min(geo.size.width * 0.94, geo.size.height * 0.5, 640 * s))
                            quote(board, s: s)
                            Spacer(minLength: 0)
                            controls(board, s: s, width: min(geo.size.width * 0.6, 300 * s))
                                .padding(.bottom, 8 * s)
                        }
                    }
                }
                if paused {
                    PauseOverlay(scale: s, resume: { paused = false }, restart: restart)
                }
                if let result {
                    ResultOverlay(result: result, scale: s, restart: restart, next: next)
                }
            }
        }
        .onAppear(perform: reload)
    }

    // MARK: - Sections

    private func topBar(_ b: Board, s: CGFloat) -> some View {
        HStack(spacing: 10 * s) {
            IconButton(icon: "pause.fill", size: 52 * s) { paused = true }
            Spacer(minLength: 0)
            ZStack {
                Image("level_frame_button").resizable().scaledToFit().frame(width: 220 * s)
                VStack(spacing: 0) {
                    Text(b.title).gameFont(19 * s).lineLimit(1).minimumScaleFactor(0.5)
                    Text(b.chapterName)
                        .font(.system(size: 10 * s, weight: .bold, design: .rounded))
                        .foregroundColor(.cream.opacity(0.9))
                        .lineLimit(1)
                        .minimumScaleFactor(0.5)
                }
                .padding(.horizontal, 34 * s)
            }
            Spacer(minLength: 0)
            SoundButton(size: 52 * s)
        }
        .padding(.horizontal, 14 * s)
        .padding(.top, 6 * s)
    }

    private func stats(_ b: Board, s: CGFloat) -> some View {
        let h = 38 * s
        return VStack(spacing: 6 * s) {
            HStack(spacing: 8 * s) {
                CounterPill(image: "feather_asset", text: "\(b.collected)/\(b.featherCount)", height: h)
                CounterPill(image: nil, symbol: "figure.walk", text: "\(b.steps)/\(b.stepLimit)", height: h)
            }
            HStack(spacing: 8 * s) {
                CounterPill(image: "flower_asset", text: "\(b.shields)", height: h)
                CounterPill(image: nil, symbol: "arrow.turn.up.right",
                            text: b.turnLimit > 0 ? "\(b.turns)/\(b.turnLimit)" : "\(b.turns)", height: h)
            }
            Text("\(app.t(TX.par)) \(b.par)" + (b.ordered ? "  •  \(app.t(TX.orderedFeathers)) 1→\(b.featherCount)" : ""))
                .gameFont(13 * s)
        }
    }

    private func quote(_ b: Board, s: CGFloat) -> some View {
        Text(b.path.count <= 1 ? app.t(TX.instructions) : b.quote)
            .font(.system(size: 13 * s, weight: .semibold, design: .rounded))
            .italic(b.path.count > 1)
            .foregroundColor(.cream)
            .multilineTextAlignment(.center)
            .padding(.horizontal, 14 * s)
            .padding(.vertical, 8 * s)
            .background(RoundedRectangle(cornerRadius: 14).fill(Color.bark.opacity(0.72)))
            .padding(.horizontal, 16 * s)
            .fixedSize(horizontal: false, vertical: true)
    }

    private func controls(_ b: Board, s: CGFloat, width: CGFloat) -> some View {
        HStack(spacing: 12 * s) {
            IconButton(icon: "arrow.uturn.backward", size: 58 * s) {
                guard !animating else { return }
                Core.undo()
                reloadBoard()
            }
            IconButton(icon: "lightbulb.fill", size: 58 * s, badge: "\(b.hintsLeft)") { hint() }
            Button {
                go()
            } label: {
                ZStack {
                    Capsule()
                        .fill(LinearGradient(colors: [Color(hex: "FFC53D"), Color(hex: "F08A12")], startPoint: .top, endPoint: .bottom))
                        .overlay(Capsule().stroke(Color.bark, lineWidth: 3))
                        .shadow(color: .bark.opacity(0.6), radius: 0, x: 0, y: 5)
                    HStack(spacing: 8 * s) {
                        Text(app.t(TX.go)).gameFont(26 * s).lineLimit(1).minimumScaleFactor(0.5)
                        Image(systemName: "play.fill").font(.system(size: 20 * s, weight: .black)).foregroundColor(.cream)
                    }
                    .padding(.horizontal, 14 * s)
                }
                .frame(width: width * 0.72, height: 62 * s)
            }
            .buttonStyle(PressStyle())
            IconButton(icon: "trash.fill", size: 58 * s) {
                guard !animating else { return }
                Core.clear()
                reloadBoard()
            }
        }
    }

    // MARK: - Board

    private func boardView(_ b: Board, side: CGFloat) -> some View {
        let grid = Core.constant(.gridSize)
        let cell = Core.cellSize * side
        let trail = Color(hex: b.trail)
        func center(_ i: Int) -> CGPoint {
            let c = Core.cellCenter(x: i % grid, y: i / grid)
            return CGPoint(x: c.x * side, y: c.y * side)
        }
        let chickenCell = b.path.indices.contains(chickenStep) ? b.path[chickenStep] : b.path.first ?? 0

        return ZStack {
            Image("game_frame").resizable().frame(width: side, height: side)

            ForEach(b.path.dropFirst(), id: \.self) { i in
                RoundedRectangle(cornerRadius: cell * 0.18)
                    .fill(trail.opacity(0.28))
                    .frame(width: cell * 0.92, height: cell * 0.92)
                    .position(center(i))
            }

            Path { p in
                guard let first = b.path.first else { return }
                p.move(to: center(first))
                for i in b.path.dropFirst() { p.addLine(to: center(i)) }
            }
            .stroke(trail, style: StrokeStyle(lineWidth: cell * 0.2, lineCap: .round, lineJoin: .round))
            .shadow(color: trail.opacity(0.9), radius: cell * 0.12)
            Path { p in
                guard let first = b.path.first else { return }
                p.move(to: center(first))
                for i in b.path.dropFirst() { p.addLine(to: center(i)) }
            }
            .stroke(Color.white.opacity(0.9), style: StrokeStyle(lineWidth: cell * 0.045, lineCap: .round, lineJoin: .round, dash: [cell * 0.12, cell * 0.1]))

            ForEach(0..<b.tiles.count, id: \.self) { i in
                tileView(b, i, cell: cell)
                    .position(center(i))
            }

            if b.hintCell >= 0 {
                HintMarker(size: cell * 0.95, color: .gold)
                    .position(center(b.hintCell))
            }

            Image("chicken_asset")
                .resizable()
                .scaledToFit()
                .frame(width: cell * 0.9)
                .position(center(chickenCell))
                .shadow(color: .black.opacity(0.3), radius: 3, x: 0, y: 3)
        }
        .frame(width: side, height: side)
        .contentShape(Rectangle())
        .gesture(
            DragGesture(minimumDistance: 0)
                .onChanged { value in handleTouch(at: value.location, side: side, grid: grid) }
                .onEnded { _ in dragCell = nil; lastReason = 0 }
        )
    }

    @ViewBuilder
    private func tileView(_ b: Board, _ i: Int, cell: CGFloat) -> some View {
        let onPath = b.path.contains(i)
        switch b.tile(i) {
        case .stone: asset("stone_asset", cell)
        case .flower: asset("flower_asset", cell).opacity(onPath ? 0.45 : 1)
        case .thorn: asset("barrier_asset", cell).opacity(onPath ? 0.55 : 1)
        case .log: asset("tree_asset", cell)
        case .finish: asset("finish_house_asset", cell)
        case .feather:
            ZStack(alignment: .bottomTrailing) {
                asset("feather_asset", cell).opacity(onPath ? 0.35 : 1)
                if b.ordered {
                    Text("\(b.order[i])")
                        .font(.system(size: cell * 0.26, weight: .black, design: .rounded))
                        .foregroundColor(.cream)
                        .frame(width: cell * 0.36, height: cell * 0.36)
                        .background(Circle().fill(Color.plankDark))
                        .overlay(Circle().stroke(Color.cream, lineWidth: 1.5))
                }
            }
            .frame(width: cell * 0.8, height: cell * 0.8)
        case .empty, .start: EmptyView()
        }
    }

    private func asset(_ name: String, _ cell: CGFloat) -> some View {
        Image(name).resizable().scaledToFit().frame(width: cell * 0.8, height: cell * 0.8)
    }

    // MARK: - Actions

    private func handleTouch(at point: CGPoint, side: CGFloat, grid: Int) {
        guard !animating, !paused, result == nil else { return }
        let half = Core.cellSize / 2
        let nx = point.x / side
        let ny = point.y / side
        guard let x = (0..<grid).first(where: { abs(Core.cellCenter(x: $0, y: 0).x - nx) < half }),
              let y = (0..<grid).first(where: { abs(Core.cellCenter(x: 0, y: $0).y - ny) < half }) else { return }
        let cell = y * grid + x
        guard cell != dragCell else { return }
        dragCell = cell
        let reason = Core.tap(cell: cell)
        if reason == 0 {
            Feedback.step(app)
            reloadBoard()
        } else if reason != lastReason {
            lastReason = reason
            Feedback.error(app)
            app.showToast(app.t(reason))
        }
    }

    private func hint() {
        guard !animating else { return }
        let reason = Core.hint()
        if reason == 0 {
            app.showToast(app.t(TX.hintShown))
        } else {
            Feedback.error(app)
            app.showToast(app.t(reason))
        }
        reloadBoard()
    }

    private func go() {
        guard let b = board, !animating else { return }
        guard b.finished else {
            Feedback.error(app)
            app.showToast(app.t(TX.noFinish))
            return
        }
        animating = true
        let stepTime = 0.17
        for i in 0..<b.path.count {
            DispatchQueue.main.asyncAfter(deadline: .now() + stepTime * Double(i)) {
                withAnimation(.easeInOut(duration: stepTime * 0.9)) { chickenStep = i }
                if i > 0 { Feedback.step(app) }
            }
        }
        DispatchQueue.main.asyncAfter(deadline: .now() + stepTime * Double(b.path.count) + 0.25) {
            let r = Core.submit()
            animating = false
            if r?.success == true { Feedback.success(app) } else { Feedback.error(app) }
            app.refresh()
            withAnimation(.spring()) { result = r }
        }
    }

    private func restart() {
        let index = board?.index ?? app.gameIndex
        result = nil
        paused = false
        _ = Core.begin(level: index)
        reload()
    }

    private func next(_ index: Int) {
        result = nil
        guard Core.begin(level: index) else {
            app.go(.levels)
            return
        }
        reload()
    }

    private func reload() {
        chickenStep = 0
        reloadBoard()
    }

    private func reloadBoard() {
        board = Core.board()
        if let b = board, chickenStep >= b.path.count { chickenStep = 0 }
    }
}

struct HintMarker: View {
    let size: CGFloat
    let color: Color
    @State private var pulse = false

    var body: some View {
        RoundedRectangle(cornerRadius: size * 0.2)
            .stroke(color, lineWidth: size * 0.08)
            .frame(width: size, height: size)
            .scaleEffect(pulse ? 1.0 : 0.82)
            .opacity(pulse ? 1 : 0.5)
            .onAppear {
                withAnimation(.easeInOut(duration: 0.6).repeatForever(autoreverses: true)) { pulse = true }
            }
    }
}

struct PauseOverlay: View {
    @EnvironmentObject var app: AppState
    let scale: CGFloat
    let resume: () -> Void
    let restart: () -> Void

    var body: some View {
        let s = scale
        ZStack {
            Color.black.opacity(0.55).ignoresSafeArea()
            WoodPanel(padding: 22 * s) {
                VStack(spacing: 6 * s) {
                    Text(app.t(TX.paused)).gameFont(30 * s)
                    HStack(spacing: 14 * s) {
                        SoundButton(size: 56 * s)
                        IconButton(icon: app.hapticsOn ? "iphone.radiowaves.left.and.right" : "iphone.slash", size: 56 * s) {
                            app.toggleHaptics()
                        }
                    }
                    .padding(.bottom, 6 * s)
                    WoodButton(title: app.t(TX.resume), icon: "play.fill", width: 250 * s, action: resume)
                    WoodButton(title: app.t(TX.restart), icon: "arrow.counterclockwise", width: 250 * s, action: restart)
                    WoodButton(title: app.t(TX.levels), icon: "list.bullet", width: 250 * s) { app.go(.levels) }
                    WoodButton(title: app.t(TX.menu), icon: "house.fill", width: 250 * s) { app.go(.menu) }
                }
            }
            .frame(maxWidth: 340 * s)
        }
    }
}

struct ResultOverlay: View {
    @EnvironmentObject var app: AppState
    let result: SubmitResult
    let scale: CGFloat
    let restart: () -> Void
    let next: (Int) -> Void

    var body: some View {
        let s = scale
        ZStack {
            Color.black.opacity(0.6).ignoresSafeArea()
            WoodPanel(padding: 22 * s) {
                VStack(spacing: 10 * s) {
                    Text(app.t(result.success ? TX.routeComplete : TX.routeFailed))
                        .gameFont(28 * s)
                        .multilineTextAlignment(.center)
                    if result.success {
                        Image("finish_house_asset").resizable().scaledToFit().frame(width: 80 * s)
                        StarRow(stars: result.stars ?? 0, size: 34 * s)
                    } else {
                        Image("barrier_asset").resizable().scaledToFit().frame(width: 80 * s)
                    }
                    Text(result.reason)
                        .font(.system(size: 15 * s, weight: .bold, design: .rounded))
                        .foregroundColor(.cream)
                        .multilineTextAlignment(.center)
                    if result.success {
                        VStack(spacing: 4 * s) {
                            row(app.t(TX.score), "\(result.score ?? 0)", s)
                            row(app.t(TX.steps), "\(result.steps ?? 0) (\(app.t(TX.par)) \(result.par ?? 0))", s)
                            row(app.t(TX.feathers), "+\(result.feathers ?? 0)", s)
                            if let bonus = result.dailyBonus, bonus > 0 {
                                row(app.t(TX.dailyBonus), "+\(bonus)", s)
                            }
                        }
                        .padding(10 * s)
                        .background(RoundedRectangle(cornerRadius: 12).fill(Color.bark.opacity(0.45)))
                        if let unlocked = result.unlocked, !unlocked.isEmpty {
                            VStack(spacing: 2 * s) {
                                Text(app.t(TX.newReserve)).gameFont(15 * s, color: .gold)
                                ForEach(unlocked, id: \.self) { Text($0).gameFont(14 * s) }
                            }
                        }
                    }
                    VStack(spacing: 2 * s) {
                        if result.success, result.hasNext == true, let n = result.nextIndex {
                            WoodButton(title: app.t(TX.nextLevel), icon: "forward.fill", width: 260 * s) { next(n) }
                        }
                        if !result.success {
                            WoodButton(title: app.t(TX.tryAgain), icon: "arrow.counterclockwise", width: 260 * s, action: restart)
                        } else if app.gameIndex != Core.dailyIndex {
                            WoodButton(title: app.t(TX.restart), icon: "arrow.counterclockwise", width: 260 * s, action: restart)
                        }
                        WoodButton(title: app.t(TX.menu), icon: "house.fill", width: 260 * s) { app.go(.menu) }
                    }
                }
            }
            .frame(maxWidth: 380 * s)
            .padding(20)
        }
    }

    private func row(_ title: String, _ value: String, _ s: CGFloat) -> some View {
        HStack {
            Text(title).font(.system(size: 14 * s, weight: .bold, design: .rounded)).foregroundColor(.cream.opacity(0.85))
            Spacer()
            Text(value).font(.system(size: 15 * s, weight: .heavy, design: .rounded)).foregroundColor(.gold)
        }
    }
}
