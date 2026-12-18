#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#facc15"; ACCENT2 = "#fb923c"; HERO = "jar"
TITLE = "ARA 1907 · Sourdough Starter Tracker"; SUB = "Starter jar · rise marks"; CARDS = [('PEAK IN', '~6h'), ('FEED', '50+100+100g'), ('VERDICT', 'ready')]; ROWS = ['1:2:2 at 24 C', 'peak at 14:00', 'bake at 18:00']
def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2], 16) for i in (1, 3, 5))
def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (7, 11, 20)); d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(7+int(8*y/H), 11+int(12*y/H), 20+int(18*y/H)))
    d.ellipse([-200, -240, 440, 300], fill=hx(ACCENT)+(52,))
    d.ellipse([840, 430, 1380, 920], fill=hx(ACCENT2)+(42,))
    d.rounded_rectangle([48, 36, 680, 92], 28, fill=(255,255,255,18), outline=(255,255,255,45))
    d.text((72, 50), TITLE, font=font(25, True), fill=(238,246,255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i*72
        d.rounded_rectangle([x, 36, x+60, 92], 28, fill=hx(ACCENT) if i == 0 else (255,255,255,20))
        d.text((x+16, 52), lab, font=font(20, True), fill=(10,14,22) if i == 0 else (220,232,245))
    d.text((52, 118), SUB, font=font(29, True), fill=(240,248,255))
    d.rounded_rectangle([48, 180, 700, 690], 32, fill=(255,255,255,16), outline=(255,255,255,50), width=2)
    if HERO == "board":
        d.rounded_rectangle([84, 220, 664, 640], 24, fill=(122,84,50,235), outline=hx(ACCENT)+(170,), width=3)
        for i in range(6):
            y = 250 + i*62
            d.line([(100, y), (648, y)], fill=(90,60,34,160), width=3)
        for i,(a,lab) in enumerate([(12,"12"),(15,"15"),(20,"20")]):
            ex = 210 + 330*math.cos(math.radians(-a)); ey = 580 + 330*math.sin(math.radians(-a))
            d.line([(210,580),(ex,ey)], fill=hx(ACCENT2)+(150,), width=3)
            d.text((ex+8,ey-12), lab+" deg", font=font(20, True), fill=hx(ACCENT2))
        ang = 15 + 9*math.sin(t*6.28)
        x0, y0, L = 210, 580, 380
        x1 = x0 + L*math.cos(math.radians(-ang)); y1 = y0 + L*math.sin(math.radians(-ang))
        d.polygon([(x0,y0),(x1,y1),(x1-26,y1+46),(x0+44,y0+28)], fill=(226,232,240), outline=hx(ACCENT), width=3)
        d.rounded_rectangle([x0-128,y0-4,x0+46,y0+36],16, fill=(30,22,16), outline=hx(ACCENT2), width=3)
        for i in range(5):
            x = 480 + i*36
            d.rounded_rectangle([x,290,x+24,290+16+i*14],5, fill=hx(ACCENT))
    elif HERO == "crock":
        for j in range(3):
            x = 130 + j*185; top = 300 - (j%2)*36
            d.rounded_rectangle([x, top, x+140, 640], 34, fill=(255,255,255,26), outline=hx(ACCENT)+(190,), width=3)
            lvl = top + 90 + int(14*math.sin(t*6.28+j))
            d.rounded_rectangle([x+10, lvl, x+130, 630], 26, fill=hx(ACCENT if j!=1 else ACCENT2)+(150,))
            for i in range(9):
                bx = x + 24 + (i*37 + j*53) % 96
                by = 620 - int(((t*300 + i*47 + j*80) % 260))
                r = 5 + (i % 4)*2
                d.ellipse([bx-r,by-r,bx+r,by+r], outline=(255,255,255,200), width=2)
            d.rounded_rectangle([x+16, top-26, x+124, top+6], 12, fill=hx(ACCENT2))
    elif HERO == "jar":
        x, top, bot = 250, 230, 650
        d.rounded_rectangle([x, top, x+230, bot], 30, fill=(255,255,255,24), outline=hx(ACCENT)+(200,), width=3)
        rise = 0.42 + 0.42*t
        lvl = bot - int((bot-top-60)*rise)
        d.rounded_rectangle([x+12, lvl, x+218, bot-12], 24, fill=hx(ACCENT)+(165,))
        for i in range(14):
            bx = x + 30 + (i*53) % 170; by = bot - 30 - (i*71) % max(40,(bot-lvl-40))
            r = 4 + (i % 5)*2
            d.ellipse([bx-r,by-r,bx+r,by+r], outline=(255,255,255,190), width=2)
        for i,lab in enumerate(["3x","2x","1x"]):
            y = top + 70 + i*130
            d.line([(x+230,y),(x+300,y)], fill=hx(ACCENT2), width=4)
            d.text((x+312,y-14), lab, font=font(26, True), fill=hx(ACCENT2))
        d.rounded_rectangle([x+20, top-24, x+210, top+8], 12, fill=hx(ACCENT2))
    elif HERO == "loaf":
        cx, cy = 374, 470
        d.ellipse([cx-260, cy-150, cx+260, cy+150], fill=(196,138,74,240), outline=hx(ACCENT)+(190,), width=3)
        d.ellipse([cx-220, cy-122, cx+220, cy+118], fill=(222,168,96,235))
        for i in range(4):
            ox = -150 + i*100 + int(8*math.sin(t*6.28+i))
            d.line([(cx+ox-44, cy-52),(cx+ox+44, cy+40)], fill=(120,74,34), width=16)
            d.line([(cx+ox-44, cy-58),(cx+ox+44, cy+34)], fill=(250,230,190), width=6)
        for i in range(3):
            sx = cx - 120 + i*120; ph = (t + i*0.33) % 1.0
            sy = cy - 195 - int(70*ph)
            d.arc([sx-26, sy-40, sx+26, sy+40], 200, 340, fill=(255,255,255,int(200*(1-ph))), width=6)
    elif HERO == "pizza":
        cx, cy, R = 374, 435, 205
        cols = [ACCENT, ACCENT2, "#fbbf24", "#f87171", "#fb923c", "#facc15", "#ef4444", "#f59e0b"]
        rot = int(t*40)
        for i in range(8):
            d.pieslice([cx-R,cy-R,cx+R,cy+R], rot+i*45, rot+(i+1)*45, fill=hx(cols[i])+(215,), outline=(20,12,8), width=4)
        d.ellipse([cx-R,cy-R,cx+R,cy+R], outline=(222,168,96), width=22)
        for i in range(16):
            a = math.radians(rot + i*67); rr = 55 + (i*41) % 125
            bx, by = cx+rr*math.cos(a), cy+rr*math.sin(a)
            d.ellipse([bx-17,by-17,bx+17,by+17], fill=(185,28,28), outline=(120,10,10), width=3)
        d.ellipse([cx-14,cy-14,cx+14,cy+14], fill=(255,255,255))
    for i, (lab, val) in enumerate(CARDS):
        y = 180 + i*150
        d.rounded_rectangle([740, y, 1152, y+128], 26, fill=(255,255,255,16), outline=(255,255,255,48), width=2)
        d.text((772, y+22), lab, font=font(19, True), fill=(169,188,205))
        d.text((772, y+52), val, font=font(46, True), fill=hx(ACCENT))
    ry = 180 + len(CARDS)*150 + 6
    for row in ROWS:
        if ry > 660: break
        d.text((748, ry), row, font=font(20), fill=(220,232,245)); ry += 34
    return img
def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i/12) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=110, loop=0)
    print("assets written")
if __name__ == "__main__":
    main()
