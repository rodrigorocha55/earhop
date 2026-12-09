"""Animação do README: o fone passa entre notebook, tablet e iPhone. Gera quadros PNG."""
import math, sys, os
from PIL import Image, ImageDraw, ImageFont, ImageFilter

LANG = sys.argv[1]            # en | pt
OUT = sys.argv[2]             # pasta dos quadros
ONLY = [int(x) for x in sys.argv[3].split(",")] if len(sys.argv) > 3 else None
os.makedirs(OUT, exist_ok=True)

W, H, S = 960, 500, 2         # tamanho final e supersampling
FPS, SEG = 30, 4.0
BG = (11, 18, 32); PANEL = (24, 33, 51); EDGE = (51, 65, 92); MUTED = (148, 163, 184); WHITE = (248, 250, 252)
G1, G2 = (16, 185, 129), (14, 165, 233)
F = "/usr/share/fonts/opentype/inter/"
def font(w, size): return ImageFont.truetype(F + f"Inter-{w}.otf", size * S)

T = {
 "en": dict(labels=["Windows", "Android", "iPhone"],
            cap=["Press play on your PC", "Press play on your tablet", "Press play on your iPhone"],
            sub="The other device pauses · about 3 s"),
 "pt": dict(labels=["Windows", "Android", "iPhone"],
            cap=["Inicie a reprodução no notebook", "Inicie a reprodução no tablet", "Inicie a reprodução no iPhone"],
            sub="O dispositivo anterior pausa a reprodução · cerca de 3 s"),
}[LANG]

# aparelhos: centro x, retângulo da tela (x0,y0,x1,y1) em coordenadas 1x
DY = 64
DEV = [
    dict(x=180, screen=(78, 170 + DY, 282, 296 + DY)),   # notebook
    dict(x=480, screen=(392, 176 + DY, 568, 296 + DY)),  # tablet (deitado)
    dict(x=780, screen=(742, 150 + DY, 818, 296 + DY)),  # iPhone
]
BASE_Y = 296 + DY
def hover(i):  # onde o fone fica, acima do aparelho
    return DEV[i]["x"], DEV[i]["screen"][1] - 52

def lerp(a, b, t): return a + (b - a) * t
def ease(t): t = max(0, min(1, t)); return t * t * (3 - 2 * t)
def mix(c1, c2, t): return tuple(int(lerp(a, b, t)) for a, b in zip(c1, c2))
def s(v): return int(round(v * S))

def grad_rect(size, c1, c2):
    w, h = size
    g = Image.new("RGB", (w, h))
    px = g.load()
    for x in range(w):
        for y in range(0, h):
            t = (x / max(1, w - 1) + y / max(1, h - 1)) / 2
            px[x, y] = mix(c1, c2, t)
    return g

GRAD = grad_rect((s(240), s(160)), G1, G2)

def draw_device(img, d, i, state, play_pulse):
    """state: 0 parado, 1 tocando (barras), 2 pausado. play_pulse: 0..1 botão de play aparecendo."""
    g = ImageDraw.Draw(img)
    x0, y0, x1, y1 = d["screen"]
    pad = 8 if i != 2 else 6
    if i == 0:   # notebook: tampa + base
        g.rounded_rectangle([s(x0 - pad), s(y0 - pad), s(x1 + pad), s(y1 + 2)], radius=s(12), fill=PANEL, outline=EDGE, width=s(2))
        g.rounded_rectangle([s(x0 - 34), s(y1 + 2), s(x1 + 34), s(y1 + 14)], radius=s(6), fill=EDGE)
        g.rounded_rectangle([s(d["x"] - 22), s(y1 + 2), s(d["x"] + 22), s(y1 + 6)], radius=s(2), fill=PANEL)
    else:
        g.rounded_rectangle([s(x0 - pad), s(y0 - pad), s(x1 + pad), s(y1 + pad)], radius=s(18 if i == 2 else 14), fill=PANEL, outline=EDGE, width=s(2))
        if i == 2:
            g.rounded_rectangle([s(d["x"] - 14), s(y0 + 6), s(d["x"] + 14), s(y0 + 14)], radius=s(4), fill=BG)
    # tela
    g.rounded_rectangle([s(x0), s(y0), s(x1), s(y1)], radius=s(8 if i != 2 else 12), fill=(15, 23, 42))
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    if state == 1:   # barras de som animadas
        n = 5
        bw, gap = 8, 7
        total = n * bw + (n - 1) * gap
        for k in range(n):
            h = 14 + 30 * (0.5 + 0.5 * math.sin(TNOW * 7.0 + k * 1.3 + i))
            bx = cx - total / 2 + k * (bw + gap)
            box = [s(bx), s(cy - h / 2), s(bx + bw), s(cy + h / 2)]
            m = Image.new("L", img.size, 0)
            ImageDraw.Draw(m).rounded_rectangle(box, radius=s(4), fill=255)
            img.paste(GRAD.resize((box[2] - box[0] + 1, box[3] - box[1] + 1)), (box[0], box[1]), m.crop(box).resize((box[2] - box[0] + 1, box[3] - box[1] + 1)))
    elif state == 2:   # pausado
        for dx in (-9, 5):
            g.rounded_rectangle([s(cx + dx), s(cy - 12), s(cx + dx + 5), s(cy + 12)], radius=s(2), fill=MUTED)
    if play_pulse > 0:   # botão de play aparecendo
        p = ease(play_pulse)
        r = 26 * (0.6 + 0.4 * p) * (1 + 0.08 * math.sin(play_pulse * math.pi))
        a = int(255 * p)
        layer = Image.new("RGBA", img.size, (0, 0, 0, 0))
        lg = ImageDraw.Draw(layer)
        lg.ellipse([s(cx - r), s(cy - r), s(cx + r), s(cy + r)], fill=(255, 255, 255, a))
        tri = [(s(cx - r * 0.28), s(cy - r * 0.42)), (s(cx - r * 0.28), s(cy + r * 0.42)), (s(cx + r * 0.46), s(cy))]
        lg.polygon(tri, fill=(14, 116, 144, a))
        img.alpha_composite(layer) if img.mode == "RGBA" else img.paste(layer, (0, 0), layer)
    # rótulo
    lf = font("Medium", 17)
    g.text((s(d["x"]), s(BASE_Y + 46)), T["labels"][i], font=lf, fill=MUTED, anchor="mm")

def draw_bud(img, x, y, scale=1.0, glow=0.0):
    layer = Image.new("RGBA", img.size, (0, 0, 0, 0))
    lg = ImageDraw.Draw(layer)
    if glow > 0:
        r = 34 + 18 * glow
        a = int(110 * (1 - glow))
        lg.ellipse([s(x - r), s(y - r), s(x + r), s(y + r)], outline=(103, 232, 249, a), width=s(3))
    for dx, flip in ((-12, 1), (12, -1)):
        bx = x + dx * scale
        # cabeça
        hr = 11 * scale
        lg.ellipse([s(bx - hr), s(y - hr - 6 * scale), s(bx + hr), s(y + hr - 6 * scale)], fill=(255, 255, 255, 255))
        # haste
        lg.rounded_rectangle([s(bx - 3.5 * scale + flip * 2 * scale), s(y - 2 * scale), s(bx + 3.5 * scale + flip * 2 * scale), s(y + 24 * scale)], radius=s(3.5 * scale), fill=(226, 232, 240, 255))
        lg.ellipse([s(bx - 4 * scale - flip * 3 * scale), s(y - 9 * scale), s(bx + 2 * scale - flip * 3 * scale), s(y - 3 * scale)], fill=(148, 163, 184, 255))
    sh = layer.filter(ImageFilter.GaussianBlur(s(6)))
    shadow = Image.new("RGBA", img.size, (0, 0, 0, 0))
    shadow.paste((0, 0, 0, 90), (0, 0), sh.split()[3])
    img.alpha_composite(shadow, (0, s(4)))
    img.alpha_composite(layer)

ICON = Image.open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "icon-1024.png")).convert("RGBA").resize((s(28), s(28)), Image.LANCZOS)

ORDER = [2, 0, 1]   # começa no iPhone; vai para notebook, tablet, iPhone
TOTAL = SEG * 3
frames = int(TOTAL * FPS)
for f in range(frames):
    if ONLY and f not in ONLY:
        continue
    t = f / FPS
    TNOW = t
    k = int(t // SEG); u = t - k * SEG
    a, b = ORDER[k], ORDER[(k + 1) % 3]
    img = Image.new("RGBA", (s(W), s(H)), BG + (255,))
    states = [0, 0, 0]
    pulses = [0, 0, 0]
    if u < 1.0: states[a] = 1
    else: states[a] = 2
    if u >= 0.4: pulses[b] = min(1, (u - 0.4) / 0.4) * (1 if u < 1.6 else max(0, 1 - (u - 1.6) / 0.3))
    if u >= 2.6: states[b] = 1; pulses[b] = 0
    for i, d in enumerate(DEV):
        draw_device(img, d, i, states[i], pulses[i])
    # fone: voa de a até b
    ax, ay = hover(a); bx, by = hover(b)
    if u < 1.0:
        x, y, glow = ax, ay + 2 * math.sin(t * 3), 0
    elif u < 2.6:
        p = ease((u - 1.0) / 1.6)
        x = lerp(ax, bx, p); y = lerp(ay, by, p) - math.sin(p * math.pi) * 36
        glow = 0
        # rastro pontilhado
        g = ImageDraw.Draw(img)
        for q in range(1, 9):
            pp = p - q * 0.035
            if pp <= 0: break
            tx = lerp(ax, bx, pp); ty = lerp(ay, by, pp) - math.sin(pp * math.pi) * 36
            r = 3.2 * (1 - q / 10)
            g.ellipse([s(tx - r), s(ty - r), s(tx + r), s(ty + r)], fill=mix(BG, (103, 232, 249), 1 - q / 9))
    else:
        x, y = bx, by + 2 * math.sin(t * 3)
        glow = min(1, (u - 2.6) / 0.7) if u < 3.3 else 0
    draw_bud(img, x, y, 1.0, glow)
    # legendas
    g = ImageDraw.Draw(img)
    ca = ease((u - 0.3) / 0.4) * (1 - ease((u - 3.6) / 0.35))
    if ca > 0:
        g.text((s(W / 2), s(52)), T["cap"][b], font=font("SemiBold", 30), fill=mix(BG, WHITE, ca), anchor="mm")
    sa = ease((u - 1.0) / 0.4) * (1 - ease((u - 3.6) / 0.35))
    if sa > 0:
        g.text((s(W / 2), s(90)), T["sub"], font=font("Regular", 18), fill=mix(BG, MUTED, sa), anchor="mm")
    # marca
    img.alpha_composite(ICON, (s(W - 132), s(H - 44)))
    g.text((s(W - 96), s(H - 30)), "EarHop", font=font("SemiBold", 17), fill=WHITE, anchor="lm")
    img.convert("RGB").resize((W, H), Image.LANCZOS).save(f"{OUT}/f{f:04d}.png")
