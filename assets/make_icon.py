from PIL import Image,ImageDraw
from pathlib import Path
out=Path(__file__).with_name("hope-toolkit.ico")
im=Image.new("RGBA",(256,256),(0,0,0,0)); d=ImageDraw.Draw(im)
d.rounded_rectangle((12,12,244,244),radius=56,fill="#101722",outline="#2a5061",width=5)
# four Windows tiles, linked by a teal pulse.
for x,y in [(56,54),(136,54),(56,134),(136,134)]:
    d.rounded_rectangle((x,y,x+64,y+64),radius=12,fill="#225567",outline="#49d6c3",width=3)
d.line([(34,154),(78,154),(96,110),(128,181),(152,93),(171,126),(222,126)],fill="#b1fff0",width=12,joint="curve")
im.save(out,format="ICO",sizes=[(16,16),(24,24),(32,32),(48,48),(64,64),(128,128),(256,256)])

