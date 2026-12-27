"""Turn --demo frame buffers into a timestamped 15-second local product clip."""
from pathlib import Path
import subprocess
import sys
src=Path(sys.argv[1]) if len(sys.argv)>1 else Path("target/check-demo")
images=sorted(src.glob("demo-*.png"))
mini=sorted(src.glob("mini-*.png"))
assert mini
assert len(images)>15
def stamp(f):
    return int(f.stem.split("-")[1])/1000
# Optionally hold the last selected history frame to make the incident readable.
if "--hold-history" in sys.argv:
    images=[f for f in images if stamp(f)<9]+[images[-1]]

sequence=[]
for i,f in enumerate(images):
    dt=stamp(images[i+1])-stamp(f) if i+1<len(images) else .1
    if "--hold-history" in sys.argv and i+2==len(images): dt=9-stamp(f)
    sequence.extend([f"file '{f.name}'",f"duration {max(.001,dt):.4f}"])
sequence.append(f"file '{images[-1].name}'")
(src/"frames.txt").write_text("\n".join(sequence))
filters=("[0:v]scale=1280:814:flags=lanczos,fps=30,tpad=stop_mode=clone:stop_duration=7[app];"
         "[1:v]scale=366:-2,pad=iw+4:ih+4:2:2:color=0x484848[mini];"
         "[app][mini]overlay=W-w-38:100:enable='between(t,12,14)'[shot];"
         "[2:v]scale=96:96[mark];"
         "[shot]drawbox=x=0:y=0:w=iw:h=ih:color=0x101010:t=fill:enable='gte(t,14)'[base];"
         "[base][mark]overlay=(W-w)/2:260:enable='gte(t,14)',"
         "drawtext=fontfile='C\\:/Windows/Fonts/seguisb.ttf':text='Velltick':fontsize=42:fontcolor=white:x=(w-tw)/2:y=378:enable='gte(t,14)',"
         "drawtext=fontfile='C\\:/Windows/Fonts/segoeui.ttf':text='Rewind the slowdown.':fontsize=26:fontcolor=0xaaaaa6:x=(w-tw)/2:y=443:enable='gte(t,14)'")
subprocess.run(["ffmpeg","-v","error","-y","-f","concat","-safe","0","-i",str(src/"frames.txt"),"-loop","1","-i",str(mini[len(mini)//2]),"-loop","1","-i","assets/velltick.png","-filter_complex",filters,"-an","-t","15","-c:v","libx264","-preset","fast","-crf","17","-pix_fmt","yuv420p","-movflags","+faststart","dist/Velltick-demo.mp4"],check=True)


