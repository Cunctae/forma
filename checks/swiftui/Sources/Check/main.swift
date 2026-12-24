import AppKit
import Cunctum
import SwiftUI

struct Gallery: View {
    @State private var text = "ada@example.com"
    @State private var isOn = true
    @State private var isOff = false
    @State private var volume = 0.25

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            HStack {
                Button("Save") {}.buttonStyle(.cunctumButton())
                Button("Save") {}.buttonStyle(.cunctumButton(size: .medium, variant: .filled))
                Button("Disabled") {}.buttonStyle(.cunctumButton(variant: .filled)).disabled(true)
            }
            TextField("Email", text: $text).cunctumInput()
            HStack {
                Toggle("Checked", isOn: $isOn).toggleStyle(.cunctumCheckbox())
                Toggle("Not checked", isOn: $isOff).toggleStyle(.cunctumCheckbox())
            }
            Slider(value: $volume).cunctumSlider()
            Text("Heading").cunctumLabel(kind: .h1)
            Text("Small text").cunctumLabel(kind: .p12)
            HStack { ForEach(CunctumIconName.allCases, id: \.self) { CunctumIcon($0, label: Text("Icon")) } }
            CunctumCard {
                CunctumAvatar(label: Text("Ada"), size: .medium) { Text("🥸") }
                VStack(alignment: .leading) {
                    Text("Title").cunctumLabel(kind: .h2)
                    Text("Description").cunctumLabel()
                }
                CunctumSeparator(.vertical).frame(height: 40)
                Button("Open") {}.buttonStyle(.cunctumButton())
            }
            ProgressView(value: 0.5).progressViewStyle(.cunctumProgress())
            CunctumSeparator()
        }
        .padding(24)
        .frame(width: 480)
        .background(.white)
        .environment(\.colorScheme, .light)
        .environment(\.controlActiveState, .key)
    }
}

/// Draws a view and returns its pixels.
@MainActor func draw(_ view: some View) -> NSBitmapImageRep {
    let host = NSHostingView(rootView: view)
    host.frame = CGRect(origin: .zero, size: host.fittingSize)
    let window = NSWindow(contentRect: host.frame, styleMask: .borderless, backing: .buffered, defer: false)
    window.contentView = host
    host.layoutSubtreeIfNeeded()
    RunLoop.main.run(until: Date().addingTimeInterval(0.3))
    let image = host.bitmapImageRepForCachingDisplay(in: host.bounds)!
    host.cacheDisplay(in: host.bounds, to: image)
    // The screen's color profile would shift every color.
    return image.converting(to: .sRGB, renderingIntent: .default)!
}

/// Compares the pixel at a relative position with a color from the CSS.
@MainActor func check(_ name: String, _ view: some View, x: Double, y: Double, is expected: Int) -> Bool {
    let image = draw(view.environment(\.colorScheme, .light))
    let color = image.colorAt(x: Int(Double(image.pixelsWide) * x), y: Int(Double(image.pixelsHigh) * y))!
    let actual = [color.redComponent, color.greenComponent, color.blueComponent].map { Int(($0 * 255).rounded()) }
    let wanted = [expected >> 16, expected >> 8 & 255, expected & 255]
    let isClose = zip(actual, wanted).allSatisfy { abs($0 - $1) <= 3 }
    if !isClose { print("FAILED \(name): \(actual) is not \(wanted)") }
    return isClose
}

let app = NSApplication.shared
app.setActivationPolicy(.prohibited)
let results = [
    check("filled button", Button("A") {}.buttonStyle(.cunctumButton(size: .large, variant: .filled)), x: 0.15, y: 0.5, is: 0x943E0D),
    check("button border", Button("A") {}.buttonStyle(.cunctumButton(size: .large)), x: 0.5, y: 0.01, is: 0x000000),
    check("disabled button", Button("A") {}.buttonStyle(.cunctumButton(size: .large, variant: .filled)).disabled(true), x: 0.15, y: 0.5, is: 0xFAFAFA),
    check("checked box", Toggle("", isOn: .constant(true)).toggleStyle(.cunctumCheckbox()).labelsHidden().frame(width: 20).clipped(), x: 0.5, y: 0.2, is: 0xA80A00),
    check("avatar", CunctumAvatar(label: Text("A")) { Text("") }, x: 0.5, y: 0.1, is: 0x64B5F6),
    check("avatar corner", CunctumAvatar(label: Text("A")) { Text("") }.background(.white), x: 0.13, y: 0.13, is: 0xFFFFFF),
    check("progress done", ProgressView(value: 0.5).progressViewStyle(.cunctumProgress()).frame(width: 200), x: 0.4, y: 0.5, is: 0xA80A00),
    check("progress left", ProgressView(value: 0.5).progressViewStyle(.cunctumProgress()).frame(width: 200), x: 0.6, y: 0.5, is: 0xFFEBEE),
    check("separator", CunctumSeparator().frame(width: 100), x: 0.5, y: 0.5, is: 0xA80A00),
]
if let path = CommandLine.arguments.dropFirst().first {
    try draw(Gallery()).representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: path))
}
print(results.allSatisfy { $0 } ? "all Apple checks passed" : "some Apple checks failed")
exit(results.allSatisfy { $0 } ? 0 : 1)
