import csv
import os
import random
import shutil
import subprocess
import textwrap

OUTPUT_DIR = "rendered_reels"
FONT_DIR = "fonts"
os.makedirs(OUTPUT_DIR, exist_ok=True)
os.makedirs(FONT_DIR, exist_ok=True)

shutil.copyfile(r"C:\Windows\Fonts\arialbd.ttf", os.path.join(FONT_DIR, "arialbd.ttf"))
shutil.copyfile(r"C:\Windows\Fonts\arial.ttf", os.path.join(FONT_DIR, "arial.ttf"))

BG_PALETTES = ["0x090b10", "0x0b0f19", "0x0a0d14", "0x0d111a"]

def wrap_lines(text: str, width: int = 23) -> str:
    return "\n".join(textwrap.wrap(text, width=width))

def render_reel(hook_id: str, hook_text: str, cta_text: str) -> None:
    output_path = os.path.join(OUTPUT_DIR, f"{hook_id}.mp4")
    hook_txt_path = os.path.join(OUTPUT_DIR, f"{hook_id}_hook.txt")
    cta_txt_path = os.path.join(OUTPUT_DIR, f"{hook_id}_cta.txt")

    with open(hook_txt_path, "w", encoding="utf-8") as f:
        f.write(wrap_lines(hook_text, width=23))

    with open(cta_txt_path, "w", encoding="utf-8") as f:
        f.write(wrap_lines(cta_text, width=28))

    duration = round(random.uniform(7.6, 8.4), 2)
    bg_color = random.choice(BG_PALETTES)
    y_offset = random.randint(-145, -115)
    freq = random.randint(175, 220)

    try:
        filter_complex = (
            f"[0:v][1:v]overlay=x='-W+(W*t/{duration})':y=0,"
            f"drawtext=fontfile=fonts/arialbd.ttf:text='SLEZAR // STACK AUDIT':expansion=none:"
            f"fontcolor=0x60a5fa:fontsize=30:x=(w-text_w)/2:y=240,"
            f"drawtext=fontfile=fonts/arialbd.ttf:"
            f"textfile=rendered_reels/{hook_id}_hook.txt:expansion=none:"
            f"fontcolor=white:fontsize=64:line_spacing=20:"
            f"x=(w-text_w)/2:y=(h-text_h)/2{y_offset},"
            f"drawtext=fontfile=fonts/arial.ttf:"
            f"textfile=rendered_reels/{hook_id}_cta.txt:expansion=none:"
            f"fontcolor=0x10b981:fontsize=42:line_spacing=14:"
            f"x=(w-text_w)/2:y=(h/2)+270,"
            f"noise=alls=2:allf=t[vout]"
        )

        cmd = [
            "ffmpeg",
            "-y",
            "-f", "lavfi",
            "-i", f"color=c={bg_color}:s=1080x1920:d={duration}:r=30",
            "-f", "lavfi",
            "-i", f"color=c=0x3b82f6:s=1080x14:d={duration}:r=30",
            "-f", "lavfi",
            "-i", f"sine=frequency={freq}:sample_rate=44100:duration={duration}",
            "-filter_complex", filter_complex,
            "-map", "[vout]",
            "-map", "2:a",
            "-af", "volume=0.015",
            "-c:v", "libx264",
            "-pix_fmt", "yuv420p",
            "-c:a", "aac",
            "-b:a", "128k",
            "-shortest",
            output_path,
        ]

        print(f"[{hook_id}] Rendering ({duration}s, {bg_color}) -> {output_path} ...")
        result = subprocess.run(cmd, capture_output=True, text=True)
        if result.returncode != 0:
            print("FFmpeg Error:\n", result.stderr)
            raise RuntimeError(f"FFmpeg failed on {hook_id}")
    finally:
        for tmp in (hook_txt_path, cta_txt_path):
            if os.path.exists(tmp):
                os.remove(tmp)

def main() -> None:
    with open("hooks.csv", mode="r", encoding="utf-8") as f:
        reader = csv.DictReader(f)
        count = 0
        for row in reader:
            render_reel(row["hook_id"], row["hook_text"], row["cta_text"])
            count += 1

    print(f"\nDone! Rendered {count} unique production reels inside '{OUTPUT_DIR}/'.")

if __name__ == "__main__":
    main()