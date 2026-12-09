# Gera os 3 conceitos de ícone no estilo "vidro" (iOS 27): fundo vibrante + camadas translúcidas nítidas.
def bud(id, x, y, s, rot, fill, opacity=1.0, mirror=False):
    m = -1 if mirror else 1
    k = f"{id}_{x}_{y}"
    return f'''<defs>
  <linearGradient id="{k}h" x1="0" y1="0" x2="0.3" y2="1"><stop offset="0" stop-color="#FFFFFF"/><stop offset="1" stop-color="#DCE4F0"/></linearGradient>
  <linearGradient id="{k}s" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#FFFFFF"/><stop offset="1" stop-color="#D5DEEB"/></linearGradient>
  <filter id="{k}f" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="6"/></filter>
</defs>
<g transform="translate({x} {y}) rotate({rot}) scale({s*m} {s})" opacity="{opacity}">
  <ellipse cx="6" cy="20" rx="44" ry="56" fill="#000000" opacity="0.18" filter="url(#{k}f)" transform="translate(6 10)"/>
  <path d="M6 14 C18 14 22 22 22 34 L18 96 C17 106 -3 106 -4 96 L-8 34 C-8 22 -4 14 6 14 Z" fill="url(#{k}s)"/>
  <ellipse cx="4" cy="-8" rx="42" ry="38" fill="url(#{k}h)"/>
  <ellipse cx="-34" cy="-2" rx="14" ry="17" fill="#AEBBD0"/>
  <ellipse cx="-36" cy="-4" rx="7" ry="9" fill="#C9D3E3"/>
  <path d="M-14 -38 A36 32 0 0 1 30 -36" fill="none" stroke="#FFFFFF" stroke-width="6" stroke-linecap="round"/>
  <circle cx="22" cy="2" r="5" fill="#7C8AA3" opacity="0.55"/>
</g>'''

def icon(n, size):
    p = f"c{n}_{size}"
    if n == 1:
        bg = f'<linearGradient id="{p}bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#7C3AED"/><stop offset="0.55" stop-color="#EC4899"/><stop offset="1" stop-color="#FB923C"/></linearGradient>'
        glass = f'<linearGradient id="{p}gl" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FFFFFF" stop-opacity="0.95"/><stop offset="1" stop-color="#FFE4F1" stop-opacity="0.85"/></linearGradient>'
        body = f'''<path d="M58 132 Q92 52 140 86" fill="none" stroke="#FFFFFF" stroke-width="9" stroke-linecap="round" stroke-dasharray="1 15" opacity="0.85"/>
{bud(p, 62, 128, 0.62, -18, "#FFFFFF", 0.32)}
{bud(p, 142, 112, 0.78, 16, f"url(#{p}gl)", 1, True)}'''
        defs = bg + glass
    elif n == 2:
        bg = f'<linearGradient id="{p}bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#2563EB"/><stop offset="1" stop-color="#06B6D4"/></linearGradient>'
        ring = f'<linearGradient id="{p}rg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#FFFFFF" stop-opacity="0.75"/><stop offset="1" stop-color="#FFFFFF" stop-opacity="0.15"/></linearGradient>'
        body = f'''<circle cx="100" cy="100" r="62" fill="none" stroke="url(#{p}rg)" stroke-width="18"/>
<path d="M150 64 l16 -4 -4 16" fill="none" stroke="#FFFFFF" stroke-width="8" stroke-linecap="round" stroke-linejoin="round" opacity="0.9"/>
<path d="M50 136 l-16 4 4 -16" fill="none" stroke="#FFFFFF" stroke-width="8" stroke-linecap="round" stroke-linejoin="round" opacity="0.55"/>
{bud(p, 100, 104, 0.74, 14, "#FFFFFF", 1, True)}'''
        defs = bg + ring
    else:
        bg = f'<linearGradient id="{p}bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#10B981"/><stop offset="1" stop-color="#0EA5E9"/></linearGradient>'
        body = f'''<rect x="30" y="54" width="62" height="96" rx="14" fill="#FFFFFF" opacity="0.28"/>
<rect x="38" y="62" width="46" height="72" rx="6" fill="#FFFFFF" opacity="0.22"/>
<rect x="104" y="70" width="70" height="48" rx="8" fill="#FFFFFF" opacity="0.28"/>
<rect x="96" y="120" width="86" height="10" rx="5" fill="#FFFFFF" opacity="0.28"/>
{bud(p, 104, 112, 0.66, 12, "#FFFFFF", 1, True)}'''
        defs = bg
    shine = f'<linearGradient id="{p}sh" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FFFFFF" stop-opacity="0.35"/><stop offset="0.5" stop-color="#FFFFFF" stop-opacity="0"/></linearGradient>'
    return f'''<svg width="{size}" height="{size}" viewBox="0 0 200 200" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="Ícone EarHop conceito {n}"><defs>{defs}{shine}</defs>
<rect width="200" height="200" rx="45" fill="url(#{p}bg)"/>
{body}
<rect width="200" height="200" rx="45" fill="url(#{p}sh)"/>
<rect x="1.5" y="1.5" width="197" height="197" rx="44" fill="none" stroke="#FFFFFF" stroke-opacity="0.35" stroke-width="3"/>
</svg>'''

if __name__ == "__main__":
    import sys
    row = "".join(f'<g transform="translate({20+i*230} 20)">{icon(i+1,200).replace("<svg","<svg x=\"0\" y=\"0\"")}</g>' for i in range(3))
    open("preview.svg","w").write(f'<svg xmlns="http://www.w3.org/2000/svg" width="710" height="240"><rect width="710" height="240" fill="#F1F5F9"/>{row}</svg>')
