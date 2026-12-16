"""Regenerates assets/icon.png and assets/icon.ico (requires Pillow).
The blue mark follows assets/mark.svg (the LuaProtect logo)."""
from PIL import Image, ImageChops, ImageDraw, ImageFilter

S = 2048  # supersampled, downscaled at the end
TOP, BOT = (239, 59, 45), (110, 14, 20)  # bright red -> deep crimson


def lerp(a, b, t):
    return tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3))


def mask_round(box, r):
    m = Image.new("L", (S, S), 0)
    ImageDraw.Draw(m).rounded_rectangle(box, radius=r, fill=255)
    return m


# glossy rust body
body = Image.new("RGBA", (S, S))
px = ImageDraw.Draw(body)
for y in range(S):
    px.line((0, y, S, y), fill=lerp(TOP, BOT, y / S) + (255,))
m = mask_round((0, 0, S - 1, S - 1), 470)
icon = Image.new("RGBA", (S, S), (0, 0, 0, 0))
icon.paste(body, mask=m)

# soft top highlight
hl = Image.new("RGBA", (S, S), (0, 0, 0, 0))
ImageDraw.Draw(hl).ellipse((-400, -1500, S + 400, 800), fill=(255, 255, 255, 40))
hl.putalpha(ImageChops.multiply(hl.getchannel("A"), m))
icon = Image.alpha_composite(icon, hl)

# inner border: lighter at top, darker at bottom
ring = ImageChops.subtract(m, mask_round((14, 14, S - 15, S - 15), 456))
edge = Image.new("RGBA", (S, S))
ep = ImageDraw.Draw(edge)
for y in range(S):
    ep.line((0, y, S, y), fill=(255, 255, 255, int(150 - 110 * y / S)))
edge.putalpha(ImageChops.multiply(edge.getchannel("A"), ring))
icon = Image.alpha_composite(icon, edge)

# white mark (84x100 units), centered
sc = 9.4
ox, oy = (S - 84 * sc) / 2, (S - 100 * sc) / 2
def P(x, y): return (ox + x * sc, oy + y * sc)
def mark_mask():
    mm = Image.new("L", (S, S), 0)
    d = ImageDraw.Draw(mm)
    d.rounded_rectangle((*P(0, 0), *P(30, 100)), radius=7 * sc, fill=255)
    d.rounded_rectangle((*P(38, 70), *P(68, 100)), radius=7 * sc, fill=255)
    d.rectangle((*P(38, 0), *P(54, 60)), fill=255)
    d.pieslice((*P(24, 0), *P(84, 60)), -90, 90, fill=255)
    return mm
mm = mark_mask()
# blue glow behind the mark so red and blue blend softly
glow = Image.new("RGBA", (S, S), (59, 130, 246, 0))
glow.putalpha(mm.filter(ImageFilter.GaussianBlur(150)).point(lambda v: min(255, int(v * 1.5))))
icon = Image.alpha_composite(icon, glow)
shadow = Image.new("RGBA", (S, S), (40, 0, 20, 0))
shadow.putalpha(mm.filter(ImageFilter.GaussianBlur(28)).point(lambda v: int(v * 0.4)))
icon = Image.alpha_composite(icon, ImageChops.offset(shadow, 0, 26))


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
dm = Image.new("L", (S, S), 0)
dd = ImageDraw.Draw(dm)
dd.rounded_rectangle((*P(0, 0), *P(30, 100)), radius=7 * sc, fill=255)
dd.rounded_rectangle((*P(38, 70), *P(68, 100)), radius=7 * sc, fill=255)
lm = Image.new("L", (S, S), 0)
ld = ImageDraw.Draw(lm)
ld.rectangle((*P(38, 0), *P(54, 60)), fill=255)
ld.pieslice((*P(24, 0), *P(84, 60)), -90, 90, fill=255)
icon.paste(dark, mask=dm)
icon.paste(light, mask=lm)

big = icon.resize((1024, 1024), Image.LANCZOS)
big.resize((256, 256), Image.LANCZOS).save("assets/icon.png")
big.save("assets/icon.ico", sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
