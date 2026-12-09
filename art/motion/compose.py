"""Monta o motion do EarHop a partir dos clipes do Flow: legendas, desfoque de marca, cartão final.
uso: python3 compose.py <en|pt> <saida.mp4> [tempos para prévia]"""
import subprocess, sys, math, os
import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter

LANG, OUT = sys.argv[1], sys.argv[2]
PREVIEW = [float(x) for x in sys.argv[3].split(",")] if len(sys.argv) > 3 else None
W, H, FPS = 1280, 720, 24
HERE = os.path.dirname(os.path.abspath(__file__))
F = "/usr/share/fonts/opentype/inter/"
def font(w, px): return ImageFont.truetype(F + f"Inter-{w}.otf", px)

TXT = {
 "en": ["Your headphones, on every device.", "Press play on the PC. The phone pauses.", "Then on the tablet.", "And back to the phone.",
        "Automatic headphone switching", "iPhone · Android · Windows — free and open source", "≈ 3 s"],
 "pt": ["Seu fone em todos os dispositivos.", "Reprodução no notebook. O celular pausa.", "Depois, no tablet.", "E de volta ao celular.",
        "Troca automática de fone de ouvido", "iPhone · Android · Windows — gratuito e de código aberto", "≈ 3 s"],
}[LANG]
URL = "github.com/rodrigorocha55/earhop"

def read_frames(path):
    p = subprocess.run(["ffmpeg", "-loglevel", "error", "-i", path, "-f", "rawvideo", "-pix_fmt", "rgb24", "-"], capture_output=True, check=True)
    a = np.frombuffer(p.stdout, np.uint8).reshape(-1, H, W, 3)
    return [Image.fromarray(f) for f in a]

A = read_frames(os.path.join(HERE, "clip-phone-to-pc.mp4"))   # celular -> notebook
B = read_frames(os.path.join(HERE, "clip-pc-to-tablet-to-phone.mp4"))   # notebook -> tablet -> celular
XF = 12                                            # meio segundo de transição
B0 = len(A) - XF                                   # quadro em que B começa
END0 = B0 + len(B)                                 # fim do vídeo gerado
CARD = 3 * FPS
TOTAL = END0 + CARD

# tela do notebook no clipe B (tempo local -> caixa), para desfocar a barra do site
KEYS = [(0.0, (0, 120, 290, 520)), (0.5, (0, 190, 380, 490)), (1.0, (0, 220, 400, 490)), (1.5, (10, 236, 420, 500)),
        (2.0, (30, 240, 430, 490)), (2.5, (40, 240, 440, 490)), (3.0, (50, 240, 440, 500)), (9.0, (50, 240, 440, 500))]
def screen_at(t):
    for (t0, b0), (t1, b1) in zip(KEYS, KEYS[1:]):
        if t0 <= t <= t1:
            k = (t - t0) / (t1 - t0); return [b0[i] + (b1[i] - b0[i]) * k for i in range(4)]
    return KEYS[-1][1]

def hide_brand(img, tl):
    x0, y0, x1, y1 = screen_at(tl)
    w, h = x1 - x0, y1 - y0
    box = (int(max(0, x0 - 6)), int(max(0, y0 - 4)), int(x0 + 0.5 * w), int(y0 + 0.17 * h))
    pad = 24
    big = (max(0, box[0] - pad), max(0, box[1] - pad), min(W, box[2] + pad), min(H, box[3] + pad))
    reg = img.crop(big).filter(ImageFilter.GaussianBlur(9))
    m = Image.new("L", reg.size, 0)
    ImageDraw.Draw(m).rectangle([box[0] - big[0], box[1] - big[1], box[2] - big[0], box[3] - big[1]], fill=255)
    img.paste(reg, big[:2], m.filter(ImageFilter.GaussianBlur(8)))

def ease(t): t = max(0.0, min(1.0, t)); return t * t * (3 - 2 * t)

def caption(img, t):
    caps = [(0.15, 1.45, TXT[0]), (1.55, B0 / FPS + 0.35, TXT[1]), (B0 / FPS + 0.45, B0 / FPS + 2.1, TXT[2]), (B0 / FPS + 2.2, END0 / FPS - 0.2, TXT[3])]
    band = 0.0; txts = []
    for a0, a1, txt in caps:
        al = ease((t - a0) / 0.3) * (1 - ease((t - a1 + 0.3) / 0.3))
        if al > 0: txts.append((txt, al, a0)); band = max(band, al)
    if band <= 0: return img
    img = img.convert("RGBA")
    grad = Image.new("L", (1, 170))
    for y in range(170): grad.putpixel((0, y), int(150 * (1 - y / 170) ** 1.5 * band))
    shade = Image.new("RGBA", (W, 170), (0, 0, 0, 255)); shade.putalpha(grad.resize((W, 170)))
    img.alpha_composite(shade)
    d = ImageDraw.Draw(img)
    f = font("SemiBold", 40); fb = font("SemiBold", 22)
    for txt, al, a0 in txts:
        y = 64 - 8 * (1 - ease((t - a0) / 0.3))
        cx = W / 2
        badge = txt == TXT[1]
        if badge:
            bw = d.textlength(TXT[6], font=fb) + 32
            cx -= (bw + 20) / 2
        d.text((cx + 1, y + 2), txt, font=f, fill=(0, 0, 0, int(140 * al)), anchor="mm")
        d.text((cx, y), txt, font=f, fill=(248, 250, 252, int(255 * al)), anchor="mm")
        if badge:
            tw = d.textlength(txt, font=f)
            bx0 = cx + tw / 2 + 20
            ab = al * ease((t - 2.0) / 0.3)
            if ab > 0:
                d.rounded_rectangle([bx0, y - 18, bx0 + bw, y + 18], radius=18, fill=(14, 116, 144, int(235 * ab)))
                d.text((bx0 + bw / 2, y), TXT[6], font=fb, fill=(236, 254, 255, int(255 * ab)), anchor="mm")
    return img.convert("RGB")

ICON = Image.open(os.path.join(HERE, "..", "icon-1024.png")).convert("RGBA")
def end_card(base, t):   # t: segundos desde o início do cartão
    k = ease(t / 0.6)
    img = Image.blend(base, base.filter(ImageFilter.GaussianBlur(16)), k).convert("RGBA")
    img.alpha_composite(Image.new("RGBA", (W, H), (9, 14, 26, int(185 * k))))
    d = ImageDraw.Draw(img)
    k2 = ease((t - 0.3) / 0.5)
    if k2 > 0:
        sz = int(120 * (0.85 + 0.15 * k2)); ic = ICON.resize((sz, sz), Image.LANCZOS)
        ic.putalpha(ic.split()[3].point(lambda p: int(p * k2)))
        img.alpha_composite(ic, (W // 2 - sz // 2, 236 - sz // 2))
        d.text((W / 2, 358), "EarHop", font=font("Bold", 64), fill=(248, 250, 252, int(255 * k2)), anchor="mm")
    k3 = ease((t - 0.7) / 0.5)
    if k3 > 0:
        d.text((W / 2, 426), TXT[4], font=font("SemiBold", 30), fill=(103, 232, 249, int(255 * k3)), anchor="mm")
        d.text((W / 2, 470), TXT[5], font=font("Regular", 24), fill=(148, 163, 184, int(255 * k3)), anchor="mm")
        d.text((W / 2, 540), URL, font=font("Medium", 22), fill=(203, 213, 225, int(255 * k3)), anchor="mm")
    return img.convert("RGB")

def frame(i):
    t = i / FPS
    if i < B0:
        img = A[i].copy()
    elif i < len(A):
        k = (i - B0) / XF
        b = B[i - B0].copy(); hide_brand(b, (i - B0) / FPS)
        img = Image.blend(A[i], b, ease(k))
    elif i < END0:
        img = B[i - B0].copy(); hide_brand(img, (i - B0) / FPS)
    else:
        img = B[-1].copy(); hide_brand(img, (len(B) - 1) / FPS)
        return end_card(img, (i - END0) / FPS)
    return caption(img, t)

if PREVIEW:
    for tt in PREVIEW: frame(int(tt * FPS)).save(f"{OUT}_{tt:05.2f}.png")
    sys.exit()

# vídeo
enc = subprocess.Popen(["ffmpeg", "-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{W}x{H}", "-r", str(FPS), "-i", "-",
                        "-c:v", "libx264", "-crf", "18", "-preset", "veryfast", "-pix_fmt", "yuv420p", OUT + ".video.mp4"], stdin=subprocess.PIPE)
for i in range(TOTAL): enc.stdin.write(frame(i).tobytes())
enc.stdin.close(); enc.wait()
# som: os dois clipes com transição, e fade out no cartão final
dur = TOTAL / FPS
subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-i", OUT + ".video.mp4", "-i", os.path.join(HERE, "clip-phone-to-pc.mp4"), "-i", os.path.join(HERE, "clip-pc-to-tablet-to-phone.mp4"),
    "-filter_complex", f"[1:a][2:a]acrossfade=d={XF / FPS}[a];[a]apad,atrim=0:{dur:.3f},afade=t=out:st={dur - 2.2:.3f}:d=2.2[aout]",
    "-map", "0:v", "-map", "[aout]", "-c:v", "copy", "-c:a", "aac", "-b:a", "160k", "-shortest", OUT + ".tmp.mp4"], check=True)
os.replace(OUT + ".tmp.mp4", OUT); os.remove(OUT + ".video.mp4")
print("ok", TOTAL, "quadros", f"{dur:.2f} s")
