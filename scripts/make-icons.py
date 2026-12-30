import os
from PIL import Image, ImageDraw
os.makedirs("src-tauri/icons", exist_ok=True)
def icon(size, listening=False):
    s=size; img=Image.new("RGBA",(s,s),(0,0,0,0)); d=ImageDraw.Draw(img)
    m=s*0.06; r=s*0.22
    d.rounded_rectangle([m+s*0.03,m+s*0.05,s-m+s*0.03,s-m+s*0.05],r,fill=(17,17,17,255))
    d.rounded_rectangle([m,m,s-m,s-m],r,fill=(238,233,223,255),outline=(17,17,17,255),width=max(2,int(s*0.035)))
    cx=s/2; w=s*0.20; top=s*0.20; bot=s*0.58
    col=(230,57,70,255) if listening else (29,185,84,255)
    d.rounded_rectangle([cx-w/2,top,cx+w/2,bot],w/2,fill=col,outline=(17,17,17,255),width=max(2,int(s*0.03)))
    d.arc([cx-s*0.19,s*0.34,cx+s*0.19,s*0.72],0,180,fill=(17,17,17,255),width=max(3,int(s*0.045)))
    d.line([cx,s*0.72,cx,s*0.82],fill=(17,17,17,255),width=max(3,int(s*0.045)))
    d.line([cx-s*0.13,s*0.82,cx+s*0.13,s*0.82],fill=(17,17,17,255),width=max(3,int(s*0.045)))
    return img
for name,sz,lis in [("icon.png",512,False),("32x32.png",32,False),("128x128.png",128,False),("128x128@2x.png",256,False),("tray.png",64,False),("tray-listening.png",64,True)]:
    icon(sz,lis).save(f"src-tauri/icons/{name}")
print("ok")

from PIL import Image
Image.open("src-tauri/icons/icon.png").save(
    "src-tauri/icons/icon.ico",
    sizes=[(16,16),(32,32),(48,48),(64,64),(128,128),(256,256)],
)
