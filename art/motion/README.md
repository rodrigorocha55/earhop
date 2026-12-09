# Demo video

- `clip-*.mp4`: AI-generated clips (Google Flow, Veo), no text or logos.
- `compose.py`: joins the clips, blurs a website header the AI drew on the laptop screen, adds captions (English or Portuguese) and the end card.

```sh
python3 compose.py en ../earhop-demo-en.mp4
python3 compose.py pt ../earhop-demo-pt.mp4
```

The README GIFs are made from these videos with ffmpeg (640 px, 10 fps).
