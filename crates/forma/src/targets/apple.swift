import SwiftUI

public struct FormaShadow: Sendable {
    public let color: Color
    public let x, y, blur, spread: CGFloat
}

enum FormaState {
    case hovered, pressed, focused, disabled, checked
}

struct FormaStyle {
    var background: Color?
    var foreground: Color?
    var borderColor: Color?
    var accent: Color?
    var borderWidth: CGFloat?
    var radius: CGFloat?
    var paddingX: CGFloat?
    var paddingY: CGFloat?
    var gap: CGFloat?
    var width: CGFloat?
    var height: CGFloat?
    var fontSize: CGFloat?
    var fontWeight: Font.Weight?
    var fontFamily: [String]?
    var shadow: FormaShadow?
    var transition: TimeInterval?
    var heading: AccessibilityHeadingLevel?
}

typealias FormaStyles = (Set<FormaState>) -> FormaStyle

/// A rectangle whose corners are never rounder than a half circle, as in CSS.
struct FormaShape: InsettableShape {
    let radius: CGFloat
    var inset: CGFloat = 0

    func path(in rect: CGRect) -> Path {
        let radius = min(radius, min(rect.width, rect.height) / 2)
        let rect = rect.insetBy(dx: inset, dy: inset)
        return Path(roundedRect: rect, cornerRadius: max(radius - inset, 0), style: .circular)
    }

    func inset(by amount: CGFloat) -> FormaShape { FormaShape(radius: radius, inset: inset + amount) }
}

/// Padding, background, border and shadow, in the order CSS draws them.
struct FormaBox: ViewModifier {
    let style: FormaStyle

    func body(content: Content) -> some View {
        let shape = FormaShape(radius: style.radius ?? 0)
        content
            .padding(.horizontal, style.paddingX ?? 0)
            .padding(.vertical, style.paddingY ?? 0)
            .frame(width: style.width, height: style.height)
            .background(style.background ?? .clear, in: shape)
            .overlay { shape.strokeBorder(style.borderColor ?? .clear, lineWidth: style.borderWidth ?? 0) }
            .background {
                if let shadow = style.shadow {
                    shape.fill(shadow.color)
                        .padding(-shadow.spread)
                        .blur(radius: shadow.blur / 2)
                        .offset(x: shadow.x, y: shadow.y)
                }
            }
    }
}

/// Color and font. Sizes grow with the user's text size setting.
struct FormaText: ViewModifier {
    let style: FormaStyle
    @ScaledMetric private var scale: CGFloat = 1

    func body(content: Content) -> some View {
        content
            .font(font)
            .foregroundStyle(style.foreground.map(AnyShapeStyle.init) ?? AnyShapeStyle(.foreground))
    }

    private var font: Font? {
        guard style.fontSize != nil || style.fontWeight != nil || style.fontFamily != nil else { return nil }
        let size = (style.fontSize ?? 16) * scale
        let family = style.fontFamily?.first(where: Self.isInstalled)
        let font = family.map { Font.custom($0, fixedSize: size) } ?? .system(size: size)
        return font.weight(style.fontWeight ?? .regular)
    }

    private static func isInstalled(_ name: String) -> Bool {
        #if canImport(UIKit)
        UIFont(name: name, size: 12) != nil
        #else
        NSFont(name: name, size: 12) != nil
        #endif
    }
}

struct FormaHeading: ViewModifier {
    let level: AccessibilityHeadingLevel?

    func body(content: Content) -> some View {
        if let level {
            content.accessibilityAddTraits(.isHeader).accessibilityHeading(level)
        } else {
            content
        }
    }
}

struct FormaButton: View {
    let configuration: ButtonStyleConfiguration
    let styles: FormaStyles
    @Environment(\.isEnabled) private var isEnabled
    @Environment(\.isFocused) private var isFocused
    @State private var isHovered = false

    var body: some View {
        var states: Set<FormaState> = []
        if !isEnabled { states.insert(.disabled) }
        if isEnabled && isHovered { states.insert(.hovered) }
        if isEnabled && configuration.isPressed { states.insert(.pressed) }
        if isFocused { states.insert(.focused) }
        let style = styles(states)
        return configuration.label
            .modifier(FormaText(style: style))
            .modifier(FormaBox(style: style))
            .contentShape(Rectangle())
            .onHover { isHovered = $0 }
            .animation(style.transition.map { .easeInOut(duration: $0) }, value: states)
    }
}

struct FormaInput<Content: View>: View {
    let content: Content
    let styles: FormaStyles
    @Environment(\.isEnabled) private var isEnabled
    @FocusState private var isFocused: Bool
    @State private var isHovered = false

    var body: some View {
        var states: Set<FormaState> = []
        if !isEnabled { states.insert(.disabled) }
        if isEnabled && isHovered { states.insert(.hovered) }
        if isFocused { states.insert(.focused) }
        let style = styles(states)
        return content
            .textFieldStyle(.plain)
            .focused($isFocused)
            .modifier(FormaText(style: style))
            .modifier(FormaBox(style: style))
            .onHover { isHovered = $0 }
            .animation(style.transition.map { .easeInOut(duration: $0) }, value: states)
    }
}

struct FormaCheckbox: View {
    let configuration: ToggleStyleConfiguration
    let styles: FormaStyles
    @Environment(\.isEnabled) private var isEnabled
    @State private var isHovered = false

    var body: some View {
        var states: Set<FormaState> = []
        if !isEnabled { states.insert(.disabled) }
        if isEnabled && isHovered { states.insert(.hovered) }
        if configuration.isOn { states.insert(.checked) }
        var style = styles(states)
        style.width = style.width ?? 20
        style.height = style.height ?? 20
        return Button { configuration.isOn.toggle() } label: {
            HStack {
                Image(systemName: "checkmark")
                    .resizable()
                    .scaledToFit()
                    .bold()
                    .padding((style.width ?? 20) / 4)
                    .foregroundStyle(style.foreground ?? .primary)
                    .opacity(configuration.isOn ? 1 : 0)
                    .modifier(FormaBox(style: style))
                configuration.label
            }
        }
        .buttonStyle(.plain)
        .onHover { isHovered = $0 }
        .accessibilityRepresentation { Toggle(isOn: configuration.$isOn) { configuration.label } }
    }
}

struct FormaSlider<Content: View>: View {
    let content: Content
    let styles: FormaStyles
    @Environment(\.isEnabled) private var isEnabled

    var body: some View {
        content.tint(styles(isEnabled ? [] : [.disabled]).accent)
    }
}

struct FormaProgress: View {
    let configuration: ProgressViewStyleConfiguration
    let style: FormaStyle
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var hasMoved = false

    var body: some View {
        let shape = FormaShape(radius: style.radius ?? 0)
        let part = configuration.fractionCompleted.map { min(max($0, 0), 1) }
        VStack(alignment: .leading) {
            configuration.label
            GeometryReader { space in
                shape.fill(style.accent ?? .accentColor)
                    .frame(width: space.size.width * (part ?? 0.3))
                    .offset(x: part == nil && hasMoved ? space.size.width * 0.7 : 0)
            }
            .background(style.background ?? .clear)
            .clipShape(shape)
            .frame(height: style.height ?? 4)
            configuration.currentValueLabel
        }
        .onAppear {
            guard part == nil, !reduceMotion else { return }
            withAnimation(.easeInOut(duration: 1).repeatForever()) { hasMoved = true }
        }
    }
}
