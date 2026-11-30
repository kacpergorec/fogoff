"""Quick Look daje białe rogi: przywraca przezroczystość (promień 26/120)."""
import struct, sys, zlib

data = open(sys.argv[1], "rb").read()
i, idat = 8, b""
while i < len(data):
    n = struct.unpack(">I", data[i:i + 4])[0]
    kind, body = data[i + 4:i + 8], data[i + 8:i + 8 + n]
    if kind == b"IHDR":
        w, h, depth, color = struct.unpack(">IIBB", body[:10])
        assert depth == 8 and color == 6
    if kind == b"IDAT":
        idat += body
    i += 12 + n

raw, stride, prev, rows = zlib.decompress(idat), w * 4, bytearray(w * 4), []
for y in range(h):
    start = y * (stride + 1)
    f, row = raw[start], bytearray(raw[start + 1:start + 1 + stride])
    for x in range(stride):
        a = row[x - 4] if x >= 4 else 0
        b = prev[x]
        c = prev[x - 4] if x >= 4 else 0
        if f == 1: row[x] = (row[x] + a) & 255
        elif f == 2: row[x] = (row[x] + b) & 255
        elif f == 3: row[x] = (row[x] + (a + b) // 2) & 255
        elif f == 4:
            p = a + b - c
            pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
            row[x] = (row[x] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
    rows.append(row)
    prev = row

r = w * 26 / 120
background = bytes((0x20, 0x24, 0x2F))
for y in range(h):
    for x in range(w):
        dx = max(r - (x + 0.5), (x + 0.5) - (w - r), 0)
        dy = max(r - (y + 0.5), (y + 0.5) - (h - r), 0)
        if dx and dy:
            cover = min(max(r - (dx * dx + dy * dy) ** 0.5 + 0.5, 0), 1)
            if cover < 1:
                rows[y][x * 4:x * 4 + 4] = background + bytes((round(cover * 255),))

def chunk(kind, body):
    return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))

png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0))
png += chunk(b"IDAT", zlib.compress(b"".join(b"\0" + bytes(row) for row in rows), 9)) + chunk(b"IEND", b"")
open(sys.argv[2], "wb").write(png)
