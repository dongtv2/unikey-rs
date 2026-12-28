// Draws the "VI" menu bar icon (template image: black shape, transparent letters) as a
// 1x+2x TIFF. Usage: swift make-input-icon.swift out.tiff
import AppKit

func rep(px: Int) -> NSBitmapImageRep {
    let r = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: px, pixelsHigh: px,
        bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
        colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
    r.size = NSSize(width: 16, height: 16)
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: r)
    let s: CGFloat = 16  // points; the context already scales to the pixel size
    NSColor.black.setFill()
    NSBezierPath(roundedRect: NSRect(x: s * 0.06, y: s * 0.06, width: s * 0.88, height: s * 0.88),
                 xRadius: s * 0.2, yRadius: s * 0.2).fill()
    let font = NSFont.systemFont(ofSize: s * 0.56, weight: .heavy)
    let str = NSAttributedString(string: "VI", attributes: [.font: font, .foregroundColor: NSColor.black])
    let size = str.size()
    NSGraphicsContext.current?.compositingOperation = .destinationOut
    str.draw(at: NSPoint(x: (s - size.width) / 2, y: (s - size.height) / 2))
    NSGraphicsContext.restoreGraphicsState()
    return r
}

let img = NSImage(size: NSSize(width: 16, height: 16))
img.addRepresentation(rep(px: 16))
img.addRepresentation(rep(px: 32))
try! img.tiffRepresentation!.write(to: URL(fileURLWithPath: CommandLine.arguments[1]))
