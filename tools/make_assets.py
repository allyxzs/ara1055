#!/usr/bin/env python3
"""Generate print.png and demo.gif for ARA 1055 (PIL only, offline, deterministic).

Reflects the real UI: dark sorting plant, conveyor-belt lanes per material
(paper/plastic/glass/metal) with big rate bars, green target ticks, accent #3ddc84.
"""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#3ddc84"

def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    if os.path.exists(p):
        return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def hx(c):
    return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))

# material, color, rate %, target %, contamination %
LANES = [
    ("PAPER", "#38bdf8", 80.0, 75.0, 6.0),
    ("PLASTIC", "#facc15", 55.0, 65.0, 14.0),
    ("GLASS", "#2dd4bf", 85.0, 80.0, 4.0),
    ("METAL", "#a78bfa", 90.0, 85.0, 3.0),
]

def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (5, 15, 8))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(int(5 + 8 * y / H), int(15 + 22 * y / H), int(8 + 12 * y / H)))
    d.ellipse([-200, -240, 440, 300], fill=hx(ACCENT) + (48,))
    d.ellipse([840, 440, 1380, 920], fill=(34, 197, 94, 40))
    # header pills
    d.rounded_rectangle([48, 36, 580, 92], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
    d.text((72, 50), "ARA 1055 · Recycling Monitor", font=font(26, True), fill=(236, 253, 245))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=hx(ACCENT) if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(5, 46, 22) if i == 0 else (209, 250, 229))
    d.text((52, 118), "Flow by material · sorting line", font=font(30, True), fill=(240, 253, 244))
    # conveyor belt panel
    d.rounded_rectangle([48, 180, 792, 690], 32, fill=(10, 31, 18, 235), outline=hx(ACCENT) + (120,), width=2)
    for x in range(70, 780, 58):  # belt slats, drifting with t
        xx = x + int(20 * t)
        d.line([(xx, 196), (xx, 674)], fill=(255, 255, 255, 16), width=10)
    for i, (name, color, rate, target, cont) in enumerate(LANES):
        y = 218 + i * 118
        col = hx(color)
        d.rounded_rectangle([78, y, 228, y + 44], 22, fill=col)
        d.text((96, y + 9), name, font=font(21, True), fill=(5, 46, 22))
        # big bar
        bx0, bx1, by = 252, 640, y + 2
        d.rounded_rectangle([bx0, by, bx1, by + 40], 20, fill=(255, 255, 255, 34))
        w = (bx1 - bx0) * rate / 100.0 * (0.82 + 0.18 * t)
        d.rounded_rectangle([bx0, by, bx0 + w, by + 40], 20, fill=col)
        tx = bx0 + (bx1 - bx0) * target / 100.0
        d.rounded_rectangle([tx - 3, by - 8, tx + 3, by + 48], 3, fill=hx(ACCENT))
        d.text((660, y), f"{rate:.0f}%", font=font(36, True), fill=(255, 255, 255))
        d.text((80, y + 58), f"target {target:.0f}% · contamination {cont:.0f}%", font=font(19), fill=(167, 215, 184))
    # side KPI cards
    cards = [("OVERALL RATE", "75.05%"), ("ON TARGET", "3 / 4"), ("ALERTS", "2 · plastic")]
    for i, (lab, val) in enumerate(cards):
        y = 180 + i * 132
        d.rounded_rectangle([824, y, 1152, y + 112], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
        d.text((854, y + 18), lab, font=font(19, True), fill=hx(ACCENT))
        d.text((854, y + 48), val, font=font(38, True), fill=(255, 255, 255))
    d.rounded_rectangle([824, 576, 1152, 690], 28, fill=(250, 204, 21, 28), outline=(250, 204, 21, 130), width=2)
    d.text((854, 596), "ALERT", font=font(19, True), fill=(250, 204, 21))
    d.text((854, 626), "Plastic below target", font=font(25, True), fill=(255, 255, 255))
    return img

def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1.0).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")

if __name__ == "__main__":
    main()
