"""Regenerates assets/icon.png and assets/icon.ico (requires Pillow).
Graphite glass tile with the blue LuaProtect mark (assets/mark.svg).
No glow or halo: the mark is crisp, with a tight drop shadow only."""
from PIL import Image, ImageChops, ImageDraw, ImageFilter

S = 2048  # supersampled, downscaled at the end
TOP, BOT = (71, 85, 105), (11, 17, 32)  # #475569 -> #0b1120


def lerp(a, b, t):
    return tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3))


def mask_round(box, r):
    m = Image.new("L", (S, S), 0)
    ImageDraw.Draw(m).rounded_rectangle(box, radius=r, fill=255)
    return m


# graphite body
body = Image.new("RGBA", (S, S))
px = ImageDraw.Draw(body)
for y in range(S):
    px.line((0, y, S, y), fill=lerp(TOP, BOT, y / S) + (255,))
m = mask_round((0, 0, S - 1, S - 1), 470)
icon = Image.new("RGBA", (S, S), (0, 0, 0, 0))
icon.paste(body, mask=m)

# soft top gloss
hl = Image.new("RGBA", (S, S), (0, 0, 0, 0))
ImageDraw.Draw(hl).ellipse((-500, -1500, S + 500, 820), fill=(255, 255, 255, 30))
hl.putalpha(ImageChops.multiply(hl.getchannel("A"), m))
icon = Image.alpha_composite(icon, hl)

# inner rim: bright at top, fading down
ring = ImageChops.subtract(m, mask_round((12, 12, S - 13, S - 13), 458))
edge = Image.new("RGBA", (S, S))
ep = ImageDraw.Draw(edge)
for y in range(S):
    ep.line((0, y, S, y), fill=(255, 255, 255, int(150 - 120 * y / S)))
edge.putalpha(ImageChops.multiply(edge.getchannel("A"), ring))
icon = Image.alpha_composite(icon, edge)

# mark geometry (84x100 units), centred
sc = 9.4
ox, oy = (S - 84 * sc) / 2, (S - 100 * sc) / 2 - 10


def P(x, y):
    return (ox + x * sc, oy + y * sc)


dm = Image.new("L", (S, S), 0)
dd = ImageDraw.Draw(dm)
dd.rounded_rectangle((*P(0, 0), *P(30, 100)), radius=7 * sc, fill=255)
dd.rounded_rectangle((*P(38, 70), *P(68, 100)), radius=7 * sc, fill=255)
lm = Image.new("L", (S, S), 0)
ld = ImageDraw.Draw(lm)
ld.rectangle((*P(38, 0), *P(54, 60)), fill=255)
ld.pieslice((*P(24, 0), *P(84, 60)), -90, 90, fill=255)
mm = ImageChops.lighter(dm, lm)

# tight drop shadow under the mark only
shadow = Image.new("RGBA", (S, S), (0, 0, 0, 0))
shadow.putalpha(ImageChops.offset(mm.filter(ImageFilter.GaussianBlur(22)), 0, 30).point(lambda v: int(v * 0.55)))
icon = Image.alpha_composite(icon, shadow)


def diag(c0, c1):
    w, h = 336, 400
    g = Image.new("RGB", (w, h))
    for y in range(h):
        for x in range(w):
            t = (x / 4 * 84 + y / 4 * 100) / (84 * 84 + 100 * 100)
            g.putpixel((x, y), lerp(c0, c1, t))
    g = g.resize((int(84 * sc), int(100 * sc)), Image.LANCZOS)
    full = Image.new("RGBA", (S, S))
    full.paste(g, (int(ox), int(oy)))
    return full


dark = diag((96, 165, 250), (29, 78, 216))    # #60a5fa -> #1d4ed8
light = diag((191, 219, 254), (59, 130, 246))  # #bfdbfe -> #3b82f6
icon.paste(dark, mask=dm)
icon.paste(light, mask=lm)

big = icon.resize((1024, 1024), Image.LANCZOS)
big.resize((256, 256), Image.LANCZOS).save("assets/icon.png")
big.save("assets/icon.ico", sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
