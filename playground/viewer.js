"use strict";
const $=s=>document.querySelector(s), keys=['cpu','ram','gpu','disk','down','up'],labels=['CPU','Memory','GPU','Disk','Download','Upload'];
const names=['','Editor','Build worker','Browser','File explorer','Music player'];
const demo=Array.from({length:76},(_,i)=>{
 const spike=Math.max(0,1-Math.abs(i-57)/10), busy=5+spike*69;
 return {t:(i-60)*1000,cpu:Math.round(17+busy+4*Math.sin(i)),ram:46+12*spike+i/20,gpu:9+8*Math.cos(i/3),disk:3+spike*80,down:2e5*(1+Math.sin(i/5)),up:1e4+i*632,
 rows:[[1,3,750e6,3e3,1,false,true],[2,busy,530e6+spike*2e9,1e5+spike*4e7,null,false,false],[3,6+3*Math.sin(i),2700e6,0,4,false,false],[4,1,140e6,15e3,null,false,false],[5,1,315e6,0,0,false,false]]};
});
let samples=demo, metric=0, index=60, selected=null, timer=null;
function validate(data){
 if(!data||data.velltick!==1||!Array.isArray(data.samples)||!data.samples.length||data.samples.length>10000)throw Error();
 let last=-Infinity,total=0;
 for(const s of data.samples){
 if(!Number.isSafeInteger(s.t)||s.t<last||Math.abs(s.t)>864000000||!Array.isArray(s.rows)||(total+=s.rows.length)>1000000)throw Error();
 last=s.t;
 const valid=x=>x===null||Number.isFinite(x)&&x>=0;
 if(!keys.every(k=>valid(s[k])))throw Error();
 for(const r of s.rows)if(!Array.isArray(r)||r.length!==7||!Number.isSafeInteger(r[0])||r[0]<1||!r.slice(1,5).every(valid)||typeof r[5]!=='boolean'||typeof r[6]!=='boolean')throw Error();
 }
 return data.samples;
}
const pct=v=>v==null?'—':v.toFixed(1)+'%';
function size(v){if(v==null)return '—';let i=0;while(v>=1024&&i<4){i++;v/=1024}return v.toFixed(1)+' '+['B','KB','MB','GB','TB'][i]}
const appName=id=>samples===demo?names[id]:'Process '+id;
const clock=t=>(t>0?'+':'')+(t/1000).toFixed(1)+' s';
// Match the native renderer. Limit the tangent so both Bézier controls
// stay inside the interval between successive measurements.
function tangent(left, right) {
  if (left * right <= 0) return 0;
  const limit = 1.1 * Math.min(Math.abs(left), Math.abs(right));
  return Math.max(-limit, Math.min(limit, 2 * left * right / (left + right)));
}
function trace(c, values, x, y) {
  const connected = i => i > 0 && i < values.length &&
    Number.isFinite(values[i - 1]) && Number.isFinite(values[i]) &&
    samples[i].t > samples[i - 1].t && samples[i].t - samples[i - 1].t <= 6500;
  const slope = i => (y(i) - y(i - 1)) / (x(i) - x(i - 1));
  c.lineJoin = 'round';
  c.lineCap = 'round';
  for (let i = 0; i < values.length; i++) {
    if (!Number.isFinite(values[i])) continue;
    if (!connected(i)) {
      c.moveTo(x(i), y(i));
      if (!connected(i + 1)) c.lineTo(x(i), y(i));
      continue;
    }
    const gradient = slope(i);
    const start = connected(i - 1) ? tangent(slope(i - 1), gradient) : gradient;
    const end = connected(i + 1) ? tangent(gradient, slope(i + 1)) : gradient;
    const handle = 0.45 * (x(i) - x(i - 1));
    c.bezierCurveTo(
      x(i - 1) + handle, y(i - 1) + handle * start,
      x(i) - handle, y(i) - handle * end,
      x(i), y(i)
    );
  }
}
function draw(canvas,values,percent){
 const w=canvas.clientWidth,h=canvas.clientHeight;if(!w)return;
 const d=devicePixelRatio||1;canvas.width=w*d;canvas.height=h*d;
 const c=canvas.getContext('2d');c.scale(d,d);const style=getComputedStyle(document.body);
 c.strokeStyle=style.getPropertyValue('--line');for(let i=0;i<=4;i++){c.beginPath();c.moveTo(0,h*i/4);c.lineTo(w,h*i/4);c.stroke()}
 const x=i=>(samples[i].t-samples[0].t)/Math.max(1,samples.at(-1).t-samples[0].t)*w;
 const max=percent?100:Math.max(1,...values.filter(Number.isFinite));
 c.strokeStyle=style.getPropertyValue('--ink');c.lineWidth=1.7;c.beginPath();
 trace(c, values, x, i => h - 3 - values[i] / max * (h - 6));
 c.stroke();c.lineWidth=1;c.strokeStyle=style.getPropertyValue('--sub');c.beginPath();c.moveTo(x(index),0);c.lineTo(x(index),h);c.stroke()
}
function graphs(){draw($('#graph canvas'),samples.map(s=>s[keys[metric]]),metric<4);
 if(selected!=null)draw($('#spark'),samples.map(s=>s.rows.find(r=>r[0]===selected)?.[1]??null),true)}
function render(){
 const s=samples[index];$('#scrub').max=samples.length-1;$('#scrub').value=index;$('#metric').textContent=labels[metric];$('#stamp').textContent=clock(s.t);
 Array.from($('#metrics').children).forEach((b,i)=>{b.classList.toggle('active',i===metric);const v=s[keys[i]];b.lastChild.textContent=i<4?pct(v):v==null?'—':size(v)+'/s'});
 const body=$('tbody');body.replaceChildren();
 const q=$('#find').value.toLowerCase();
 for(const [id,cpu,mem,io,gpu] of [...s.rows].sort((a,b)=>(b[1]??-1)-(a[1]??-1))){
 if(!appName(id).toLowerCase().includes(q))continue;
 const tr=body.insertRow();tr.tabIndex=0;tr.classList.toggle('selected',selected===id);
 for(const val of [appName(id),pct(cpu),size(mem),pct(gpu),size(io)])tr.insertCell().textContent=val;
 tr.onclick=()=>{selected=id;render()};tr.onkeydown=e=>{if(e.key==='Enter')tr.click()};
 }
 $('aside').hidden=selected==null;
 if(selected!=null){const r=s.rows.find(r=>r[0]===selected);$('#name').textContent=appName(selected);
 $('#details').textContent=r?['CPU     '+pct(r[1]),'Memory     '+size(r[2]),'GPU     '+pct(r[4]),'I/O per second     '+size(r[3]),r[6]?'Foreground':'',r[5]?'Window not responding':''].filter(Boolean).join('\n'):'Absent at this sample';
 $('#info').textContent='CPU history · '+(samples===demo?'Illustrative workload':'Names and paths withheld')}
 graphs()
}
function stop(){clearTimeout(timer);timer=null;$('#play').textContent='Play'}
function use(data){stop();samples=data;selected=null;index=samples.reduce((best,s,i)=>Math.abs(s.t)<Math.abs(samples[best].t)?i:best,0);$('#find').value='';
 $('#source').textContent=samples===demo?'Demonstration data · This page cannot see Windows processes. Recordings stay on this device.':'Local recording · '+samples.length+' samples · Redacted identifiers · No upload';render()}
labels.forEach((label,i)=>{const b=document.createElement('button');b.textContent=label;b.append(document.createElement('strong'));b.onclick=()=>{metric=i;render()};$('#metrics').append(b)});
$('#file').onchange=async e=>{const f=e.target.files[0];if(!f)return;
 try{if(f.size>64*1024*1024)throw Error();use(validate(JSON.parse(await f.text())))}catch{$('#source').textContent='Invalid or oversized recording. Previous data retained.'}e.target.value=''};
$('#open').onclick=()=>$('#file').click();$('#example').onclick=()=>use(demo);
$('#theme').onclick=e=>{e.target.textContent=document.body.classList.toggle('light')?'Dark':'Light';graphs()};
$('#zoom').onclick=e=>{e.target.textContent=$('#graph').classList.toggle('large')?'Collapse':'Expand'};
$('#find').oninput=render;$('#close').onclick=()=>{selected=null;render()};
$('#scrub').oninput=e=>{stop();index=Number(e.target.value);render()};
$('#peak').onclick=()=>{stop();index=samples.reduce((best,s,i)=>(s.cpu??-1)>(samples[best].cpu??-1)?i:best,0);render()};
$('#graph canvas').onclick=e=>{stop();const t=samples[0].t+e.offsetX/e.target.clientWidth*(samples.at(-1).t-samples[0].t);index=samples.reduce((j,s,i)=>Math.abs(s.t-t)<Math.abs(samples[j].t-t)?i:j,0);render()};
$('#play').onclick=()=>{if(timer){stop();return}if(index===samples.length-1)index=0;$('#play').textContent='Pause';
 function tick(){render();if(index===samples.length-1){stop();return}timer=setTimeout(()=>{index++;tick()},Math.max(30,Math.min(5000,samples[index+1].t-samples[index].t)))}tick()};
new ResizeObserver(graphs).observe($('#graph canvas'));render();
