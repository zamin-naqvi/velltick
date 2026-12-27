"""Rasterize the three polygons of assets/mark.svg into a multi-size Windows resource."""
from PIL import Image, ImageDraw
im=Image.new('RGBA',(1024,1024))
d=ImageDraw.Draw(im)
d.rounded_rectangle((0,0,1023,1023),224,'#161616')
for shape in [[(8,16),(18,16),(32,52),(22,52)],[(25,16),(35,16),(40,29),(35,42)],[(46,16),(56,16),(42,52),(32,52)]]:
    d.polygon([(x*16,y*16) for x,y in shape],'#f2f2f0')
im=im.resize((256,256),Image.Resampling.LANCZOS)
im.save("assets/velltick.png")
im.save("assets/velltick.ico",sizes=[(n,n) for n in (16,20,24,32,40,48,64,128,256)])
