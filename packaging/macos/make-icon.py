#!/usr/bin/env python3
"""Draw the app icon (red rounded square, yellow star) as a 1024px PNG using only the stdlib."""
import math
import struct
import sys
import zlib

SIZE = 1024
RADIUS = 230
MARGIN = 60
RED = (218, 37, 29)
YELLOW = (255, 205, 0)


def star(cx, cy, r_out, r_in):
    pts = []
    for i in range(10):
        a = -math.pi / 2 + i * math.pi / 5
        r = r_out if i % 2 == 0 else r_in
        pts.append((cx + r * math.cos(a), cy + r * math.sin(a)))
    return pts


def inside(poly, x, y):
    hit = False
    j = len(poly) - 1
    for i, (xi, yi) in enumerate(poly):
        xj, yj = poly[j]
        if (yi > y) != (yj > y) and x < (xj - xi) * (y - yi) / (yj - yi) + xi:
            hit = not hit
        j = i
    return hit


def in_rounded_square(x, y):
    lo, hi = MARGIN, SIZE - MARGIN
    if not (lo <= x <= hi and lo <= y <= hi):
        return False
    cx = min(max(x, lo + RADIUS), hi - RADIUS)
    cy = min(max(y, lo + RADIUS), hi - RADIUS)
    return (x - cx) ** 2 + (y - cy) ** 2 <= RADIUS**2


def main(out):
    poly = star(SIZE / 2, SIZE / 2 + 20, 330, 132)
    rows = []
    for y in range(SIZE):
        row = bytearray([0])
        for x in range(SIZE):
            # 2x2 supersampling keeps the edges smooth.
            cover = star_cover = 0
            for dy in (0.25, 0.75):
                for dx in (0.25, 0.75):
                    px, py = x + dx, y + dy
                    if in_rounded_square(px, py):
                        cover += 1
                        if inside(poly, px, py):
                            star_cover += 1
            if cover == 0:
                row += bytes((0, 0, 0, 0))
                continue
            t = star_cover / cover
            r, g, b = (round(RED[k] * (1 - t) + YELLOW[k] * t) for k in range(3))
            row += bytes((r, g, b, round(255 * cover / 4)))
        rows.append(bytes(row))

    def chunk(tag, data):
        body = tag + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(b"".join(rows), 9))
    png += chunk(b"IEND", b"")
    with open(out, "wb") as f:
        f.write(png)


if __name__ == "__main__":
    main(sys.argv[1])
