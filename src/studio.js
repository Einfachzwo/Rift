const $=id=>document.getElementById(id), each=(sel,cb)=>document.querySelectorAll(sel).forEach(cb);
const icons={game:'M8 6H16Q19 6 20 10L22 17Q21 21 18 19L15 16H9L6 19Q3 21 2 17L4 10Q5 6 8 6ZM6 11H10M8 9V13M16 10H16.1M18 12H18.1',pause:'M8 5V19M16 5V19',trash:'M3 6H21M9 6V3H15V6M5 6L6 21H18L19 6M10 10V17M14 10V17',pen:'M4 16L16 4L20 8L8 20L3 21ZM13 7L17 11',chat:'M4 4H20V16H10L5 20V16H3V4ZM7 9H17M7 12H13',
home:'M3 10 12 3 21 10V20H15V14H9V20H3Z',grid:'M3 3H10V10H3ZM14 3H21V10H14ZM3 14H10V21H3ZM14 14H21V21H14Z',
settings:'M10 3L14 3 15 5 17 6 19.5 6 21.5 10 20 12 21.5 14 19.5 18 17 18 15 19 14 21H10L9 19 7 18 4.5 18 2.5 14 4 12 2.5 10 4.5 6 7 6 9 5ZM15.5 12A3.5 3.5 0 1 1 8.5 12A3.5 3.5 0 1 1 15.5 12Z',
hide:'M12 3V15M7 10L12 15 17 10M3 15V20H21V15',display:'M3 4H21V17H3ZM8 21H16M12 17V21',
time:'M21 12A9 9 0 1 1 3 12A9 9 0 1 1 21 12M12 7V12L15.5 14',
video:'M2 5H16V19H2ZM16 10L22 7V17L16 14',
sound:'M3 9H7L12 5V19L7 15H3ZM16 8Q20 12 16 16M19 5Q25 12 19 19',
mic:'M9 5A3 3 0 0 1 15 5V11A3 3 0 0 1 9 11ZM5 11A7 7 0 0 0 19 11M12 18V22M9 22H15',
play:'M6 4L20 12 6 20Z',stop:'M5 5H19V19H5Z',tune:'M3 8H8M12 8H21M3 16H13M17 16H21M12 8A2 2 0 1 1 8 8A2 2 0 1 1 12 8M17 16A2 2 0 1 1 13 16A2 2 0 1 1 17 16',
folder:'M2 5H9L12 8H21V20H2ZM2 11H21',right:'M9 5L16 12 9 19',left:'M15 5L8 12 15 19',
refresh:'M20 5V10H15M4 19V14H9M4 10A8.3 8.3 0 0 1 20 10M20 14A8.3 8.3 0 0 1 4 14',
check:'M4 12L9 17 20 6',save:'M12 3V15M7 10L12 15 17 10M4 18V21H20V18',
memory:'M6 6H18V18H6ZM9 3V6M15 3V6M9 18V21M15 18V21M3 9H6M3 15H6M18 9H21M18 15H21M10 10H14V14H10Z',bolt:'M14 2L4 14H11L10 22 20 10H13Z',
pulse:'M2 12H7L10 4 14 20 17 12H22',
star:'M12 2L15.1 8.6 22 9.4 17 14.2 18.3 21 12 17.7 5.7 21 7 14.2 2 9.4 8.9 8.6Z',
cut:'M9 6A3 3 0 1 1 3 6A3 3 0 1 1 9 6M9 18A3 3 0 1 1 3 18A3 3 0 1 1 9 18M8 8L21 21M8 16L21 3',
copy:'M8 8H20V21H8ZM4 16H3V3H15V4',x:'M5 5L19 19M5 19L19 5',alert:'M21 12A9 9 0 1 1 3 12A9 9 0 1 1 21 12M12 7V13M12 16V17'};
function icon(name){return `<svg aria-hidden="true" viewBox="0 0 24 24" fill="`+(['play','stop'].includes(name)?'currentColor':'none')+`" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="`+icons[name]+`"/></svg>`}
Object.assign(icons,{
 wave:'M3 10V14M7.5 5V19M12 2V22M16.5 7V17M21 10V14',
 plus:'M5 12H19M12 5V19',open:'M6 18L18 6M6 6H18V18',
 list:'M4 5H5M4 12H5M4 19H5M9 5H20M9 12H20M9 19H20',
 expand:'M9 4H4V9M15 4H20V9M4 15V20H9M15 20H20V15',
 undo:'M3 10A9 9 0 1 1 5 18M3 4V10H9',
 search:'M18 10.5A7.5 7.5 0 1 1 3 10.5A7.5 7.5 0 1 1 18 10.5M16 16L21 21',
 export:'M12 16V3M7 8L12 3 17 8M4 13V20H20V13',
 stepBack:'M6 5V19M18 5L9 12 18 19Z',stepNext:'M18 5V19M6 5L15 12 6 19Z',
 more:'M5 11.5A.6.6 0 1 1 5 12.5A.6.6 0 1 1 5 11.5M12 11.5A.6.6 0 1 1 12 12.5A.6.6 0 1 1 12 11.5M19 11.5A.6.6 0 1 1 19 12.5A.6.6 0 1 1 19 11.5',
 muted:'M3 9H7L12 5V19L7 15H3ZM16 9L22 15M16 15L22 9'
});
each('[data-i]',el=>el.outerHTML=icon(el.dataset.i));


// A single static canvas, shared with setup. No animation or image requests.
function artwork(){
 const canvas=$('vista'),w=canvas.width=2360,h=canvas.height=636,g=canvas.getContext('2d',{alpha:false});
 g.fillStyle='#16152a';g.fillRect(0,0,w,h);
 function halo(x,y,r,color){
  const c=g.createRadialGradient(x,y,0,x,y,r);c.addColorStop(0,color);c.addColorStop(1,color.slice(0,7)+'00');
  g.fillStyle=c;g.fillRect(x-r,y-r,r*2,r*2)
 }
 halo(1250,560,780,'#413091c0');halo(2200,80,870,'#4051cebb');
 halo(1760,510,640,'#7822db83');
 let seed=501;
 function rand(){seed=seed*16807%2147483647;return seed/2147483647}
 for(let i=0;i<350;i++){
  const x=600+rand()*1770,y=rand()*h,r=rand()**3*3+.4;
  g.fillStyle='rgba(202,202,255,'+(.18+rand()*.65)+')';g.fillRect(x,y,r,r)
 }
 function ribbon(a,b,colors,opacity,num){
  const color=g.createLinearGradient(920,0,2380,0);
  colors.forEach((v,i)=>color.addColorStop(i/(colors.length-1),v));
  g.strokeStyle=color;
  for(let i=0;i<=num;i++){
   const t=i/num,p=a.map((n,j)=>n+(b[j]-n)*t);
   g.globalAlpha=opacity*(.12+.55*Math.pow(1-t,2)+.32*Math.pow(t,6))*(i%6===0?1:.56);
   g.lineWidth=i%6===0?2.3:1.55;
   g.beginPath();g.moveTo(p[0],p[1]);g.bezierCurveTo(...p.slice(2,8));g.bezierCurveTo(...p.slice(8));g.stroke()
  }
  g.globalAlpha=1
 }
 ribbon([600,470,1070,590,1150,-180,1650,140,1960,337,2130,180,2440,-220],
        [600,740,1190,850,1420,-80,1750,240,2010,520,2150,70,2490,-60],
        ['#9663fa','#a26eff','#8a61ff','#538bff','#5aefff'],.9,138);
 g.globalCompositeOperation='lighter';
 halo(1990,260,300,'#0179ff64');halo(1410,269,290,'#5418b572');
 ribbon([470,640,1020,150,1410,750,1710,380,2060,-36,2190,0,2550,320],
        [470,610,1080,180,1400,130,1650,300,2020,575,2310,-160,2520,-300],
        ['#1b1373','#685bfc','#cfa9ff','#309af2','#458eff'],1,152);
 ribbon([440,870,1040,380,1200,106,1550,389,1920,694,2140,108,2500,70],
        [440,880,1100,550,1350,-120,1740,485,1970,790,2280,750,2500,190],
        ['#3b2091','#c568fd','#ff74c7','#714bfc','#2b92f4'],.93,184);
 ribbon([920,750,1110,630,1430,768,1760,365,2050,0,2360,335,2490,680],
        [920,800,1230,620,1480,980,1860,495,2120,170,2370,490,2490,770],
        ['#4123a9','#a25aed','#7a77ff','#5186ff','#3cd4ff'],.98,107);
 g.globalCompositeOperation='source-over'
}
artwork();

const L=(de,en)=>document.documentElement.lang==='en'?en:de;
let resetSettings=false,statusData=null, page='home', previous='home', library=[], filter='all', current=null, tToast, seeking=false,from=0,to=0,duration=0;
const video=$('video'),form=$('config');
const defaults={audio_mode:"game",alerts:true,auto_update:true,background:true,login:false,seconds:30,display:0,height:0,fps:60,rate_version:1,mbps:0,cursor:true,mic:false,desktop:true,copy:false,sound:false,key:8};
const cmd=(op,params={})=>window.ipc.postMessage(JSON.stringify({op,...params}));
function toast(text,err=false){
 clearTimeout(tToast);const el=$('toast');el.hidden=false;el.classList.toggle('bad',err);
 el.innerHTML=icon(err?'alert':'check');let s=document.createElement('span');s.textContent=text;el.append(s);
 tToast=setTimeout(()=>el.hidden=true,err?5200:2700)
}
function opts(id,arr,label){$(id).replaceChildren(...arr.map(i=>new Option(label(i),i)))}
opts('mbps',[0,3,4,5,6,8,10,12,18,25,35,50,80],n=>n?n+' Mbit/s':'Auto');
opts('length',[15,30,45,60,90,120],n=>n+' Sekunden');
opts('shortcut',[5,6,7,8,9,10,11],n=>'F'+n);
for(const k of ['sysLevel','micLevel'])$(k).innerHTML='<i></i>'.repeat(12);
function text(id,str){if(document.documentElement.lang==='en')str=window.enText(str);const el=$(id);if(el.textContent!==str)el.textContent=str}
function show(id,on){$(id).hidden=!on}

function updatePanel(d){
 const u=d.update;
 if(!u)return;
 const s=u.status,ver='v'+u.latest,ready=s==='ready',available=s==='available',busy=s==='checking'||s==='downloading';
 const pending=form.elements.auto_update.checked!==d.cfg.auto_update;
 const next=L('Das Update wird beim Beenden installiert.','The update installs when you quit.');
 const messages={
  idle:d.cfg.auto_update?L('Rift prüft GitHub im Leerlauf und installiert signierte Updates beim Beenden.','Rift checks GitHub when idle and installs signed updates on quit.'):L('Automatische Updates sind aus. Du kannst jederzeit manuell prüfen.','Automatic updates are off. You can still check manually.'),
  checking:L('Suche auf GitHub nach Updates …','Checking GitHub for updates…'),
  empty:L('Auf GitHub ist noch kein Release veröffentlicht.','No release has been published on GitHub yet.'),
  current:L('Du hast die aktuelle Version.','You’re up to date.'),
  available:ver+' · '+(u.size/1e6).toFixed(1)+' MB · '+next,
  downloading:L('Lade und prüfe ','Downloading and verifying ')+ver+' …',
  ready:ver+L(' geprüft. Zum Installieren im Tray „Beenden“ wählen.',' verified. Select Quit in the tray to install.'),
  access:L('Privates Repo. Melde dich über GitHub CLI mit einem freigeschalteten Konto an.','Private repo. Sign in to GitHub CLI with an account that has access.'),
  offline:L('GitHub ist nicht erreichbar. Probiere es später erneut.','GitHub is unreachable. Try again later.'),
  limit:L('GitHub lässt gerade keine weiteren Anfragen zu. Versuche es später.','GitHub request limit reached. Try again later.'),
  incomplete:L('Im Release fehlen die Update-Dateien.','The release is missing its update files.'),
  invalid:L('Update konnte nicht verifiziert werden. Deine Version bleibt erhalten.','Update verification failed. Your version is unchanged.'),
  runtime:L('Neue Aufnahmebibliotheken erforderlich. Bitte das vollständige Paket verwenden.','New capture libraries required. Use the full package for this version.'),
  install:L('Installation fehlgeschlagen. Prüfe die Schreibrechte im Rift-Ordner.','Installation failed. Check write access to your Rift folder.')
 };
 const tone=busy?'busy':ready||s==='current'?'good':['idle','empty','available'].includes(s)?'normal':'error';
 if($('updatePanel').dataset.tone!==tone)$('updatePanel').dataset.tone=tone;
 text('updateTitle','Rift v'+d.version+' · Updates');
 text('updateLast',u.last&&!busy?L('Geprüft ','Checked ')+u.last:'');
 text('updateStatus',pending?L('Mit „Übernehmen“ wird die Änderung gespeichert.','Select Apply to save this change.'):messages[s]||messages.invalid);
 text('updateAuto',L('Automatisch','Automatic'));
 text('updateButton',ready?L('Später','Later'):available?L('Update laden','Download'):L('Jetzt prüfen','Check now'));
 $('updateButton').disabled=busy||!u.enabled||pending;
 $('updateButton').title=!u.enabled?L('Im Testmodus deaktiviert','Disabled in test mode'):ready?L('Diese Installation verschieben','Postpone this installation'):'';
 show('updateDot',ready||available);
 $('updateDot').title=ready?L('Update bereit','Update ready'):L('Update verfügbar','Update available')
}
$('updateButton').onclick=()=>{
 const state=statusData?.update?.status;
 cmd(state==='ready'?'skip_update':state==='available'?'prepare_update':'check_update')
};
form.elements.auto_update.onchange=()=>updatePanel(statusData);

// The Rust recorder also sends the rate table used to start a new session.
function autoRate(c){
 const h=+c.height||statusData?.nativeHeight||1080;
 const row=statusData?.rates?.find(r=>h<=r[0]);
 return row?.[c.fps==30?1:c.fps==60?2:3]||6
}
function budget(){
 const c=resetSettings?defaults:statusData?.cfg||defaults;
 const height=+form.elements.height.value, fps=+form.elements.fps.value;
 const target=+$('mbps').value||autoRate({height,fps}), len=+$('length').value;
 const gain=i=>!c.gains||c.gains[i]>0;
 const inputs=[c.audio_mode!=='off'&&(c.audio_mode!=='custom'||c.apps?.[0]),c.audio_mode==='discord'||(c.audio_mode==='custom'&&c.apps?.[1]),c.mic].map((v,i)=>v&&gain(i)?c.gains?.[i]??100:0).filter(Boolean);
 const mix=inputs.length>1||inputs.length===1&&inputs[0]!==100;
 const tracks=inputs.length?1+(mix&&c.separate!==false?inputs.length:0):0;
 const mb=Math.round(len*(target+.16*tracks)/8);
 text('budget',L('Ca. '+mb+' MB pro Clip','About '+mb+' MB per clip'));
 text('budgetRate',len+' s · '+(height||statusData?.nativeHeight||1080)+'p · '+target+L(' Mbit/s Video',' Mbps video')+(tracks?' + '+tracks+L(tracks===1?' Tonspur':' Tonspuren',tracks===1?' track':' tracks'):''))
}
function populate(cfg){
 const count=Math.max(statusData?.displays||1,cfg.display+1);
 opts('displays',Array.from({length:Math.min(count,8)},(_,i)=>i),n=>'Bildschirm '+(n+1));
 for(const field of form.elements)if(field.name){if(field.type=='checkbox')field.checked=cfg[field.name];else field.value=cfg[field.name]}
 budget();
 if(statusData)updatePanel(statusData)
}
form.onchange=budget; form.onsubmit=e=>e.preventDefault();
$('apply').onclick=()=>{
 const cfg={...(statusData?.cfg||defaults)};
 if(resetSettings)Object.assign(cfg,{...defaults,names:['','',''],devices:['',''],apps:['',''],app_ids:[0,0],app_mode:false,separate:true,gains:[100,100,100]});for(const field of form.elements)if(field.name)cfg[field.name]=field.type=='checkbox'?field.checked:Number(field.value);
 cmd('settings',{cfg})
};
$('reset').onclick=()=>{resetSettings=true;populate(defaults)};


let queue=[],libraryScroll=0,layout='grid',returnFocus='',menuTarget=null;
try{if(localStorage.getItem('rift-layout')==='list')layout='list'}catch{}
function setLayout(mode){
 if(statusData)endScrub();
 layout=mode;
 $('clips').classList.toggle('asList',layout==='list');
 for(const k of ['list','grid']){
  const b=$(k+'View');b.classList.toggle('selected',k===layout);b.setAttribute('aria-pressed',String(k===layout))
 }
 try{localStorage.setItem('rift-layout',mode)}catch{}
}
$('gridView').onclick=()=>setLayout('grid');
$('listView').onclick=()=>setLayout('list');
setLayout(layout);
function heading(){
 const labels={
  home:L('Übersicht','Home'),library:L('Bibliothek','Library'),
  favorite:L('Favoriten','Favorites'),export:L('Exporte','Exports'),trash:L('Papierkorb','Trash'),
  settings:L('Einstellungen','Settings'),mixer:'Audio'
 };
 const selected=page==='edit'?previous:page;
 const game=$('byGame').value;
 text('pageTitle',page==='library'?labels[filter]||labels.library:labels[page]||'');
 each('.nav button',b=>{
  const active=b.dataset.game?selected==='library'&&game===b.dataset.game:
   b.dataset.filter?selected==='library'&&filter===b.dataset.filter&&(!game||filter!=='all'):
   b.dataset.page===selected;
  b.classList.toggle('selected',active);
  if(active)b.setAttribute('aria-current','page');else b.removeAttribute('aria-current')
 })
}
function go(next){
 endScrub();
 const back=page==='edit'&&next===previous;
 if(page==='edit'&&next!=='edit'){
  seeking=false;drafts.clear();resetEditor();video.pause();current=null;video.removeAttribute('src');video.load();
  document.body.classList.remove('cinema')
 }
 resetSettings=false;page=next;document.body.dataset.page=page;
 for(const p of ['edit','home','settings','mixer'])show(p,p===page);
 const browsing=page==='home'||page==='library';
 show('library',browsing);show('searchBox',browsing);show('filters',page==='library');show('searchTools',page==='library'&&filter!=='trash');
 if(page==='home'){$('query').value='';$('byGame').value='';filter='all'}
 if(page==='mixer')initMixer();
 if(page==='settings')populate(statusData?.cfg||defaults);
 if(browsing){draw();cmd('refresh')}else heading();
 window.scrollTo(0,back?libraryScroll:0);
 if(back)focusCard(returnFocus)
}
function focusCard(file){
 const card=Array.from($('clips').children).find(el=>el.dataset.file===file);
 if(card)card.focus({preventScroll:true})
}
function browse(kind='all',game=''){
 filter=kind;$('query').value='';$('byGame').value=game;go('library')
}
each('button[data-page]',el=>el.onclick=()=>el.dataset.page==='library'?browse():go(el.dataset.page));
each('[data-op]',el=>el.onclick=()=>cmd(el.dataset.op));
each('[data-filter]',el=>el.onclick=()=>browse(el.dataset.filter));
$('sort').onchange=$('byGame').onchange=draw;
$('query').oninput=()=>{if(page==='home'&&$('query').value)go('library');else draw()};
$('back').onclick=()=>go(previous);
document.addEventListener('keydown',e=>{
 if(document.querySelector('dialog[open]')||document.querySelector(':popover-open'))return;
 if(e.ctrlKey&&e.key.toLowerCase()==='k'&&page!=='edit'){
   e.preventDefault();if(page!=='library'&&page!=='home')browse();$('query').focus();$('query').select();return
 }
 if(e.key==='Escape'){
  if(document.body.classList.contains('cinema')){toggleCinema();return}
  if(e.target===$('query')&&$('query').value){e.preventDefault();$('query').value='';draw();return}
  if(page!=='home')go(page==='edit'?previous:'home');
  return
 }
 if(page!=='edit'||e.target.matches('select,input,textarea,[role=slider]')||e.ctrlKey||e.altKey||e.metaKey)return;
 const key=e.key.toLowerCase();
 if(key===' '&&(!e.target.matches('button')||e.target.matches('#playPause,#stagePlay'))){e.preventDefault();togglePlay()}
 if(key==='i'||key==='o'){e.preventDefault();trim(key==='i',video.currentTime)}
 if(key==='arrowleft'||key==='arrowright'){e.preventDefault();stepFrame(key==='arrowleft'?-1:1)}
});

// A source can be reconnecting while its last buffer is still saveable.
// Only the recorder's ready flag authorizes the save action.
function capturePhase(d){
 if(d.paused)return 'paused';
 if(d.captureFailed||d.available===false)return 'error';
 if(d.waitingForWindow)return 'waiting';
 if(d.recovering)return 'recovering';
 if(d.ready)return 'ready';
 return d.active?'starting':'idle'
}
function canSave(d){
 return d.available!==false&&d.active&&d.ready&&!d.paused&&!d.captureFailed&&!d.waitingForWindow&&!d.full
}
function emptyHint(d){
 if(!d)return '';
 if(!canSave(d)){
  if(capturePhase(d)==='idle'&&!d.game&&!d.demo&&d.available)return L('Öffne dein Spiel und drücke '+d.hot+' für deinen ersten Clip.','Open your game and press '+d.hot+' for your first clip.');
  return L('Deine gespeicherten Clips erscheinen hier.','Your saved clips will appear here.')
 }
 if(d.recovering)return L('Du kannst das letzte Stück der Aufnahme noch speichern.','You can still save the last part of the recording.');
 if(d.hot!=='F'+d.cfg.key)return L('Klicke zum Speichern auf „Clip speichern“.','Click Save clip to save your first clip.');
 return L('Drücke '+d.hot+', um den ersten Clip zu speichern.','Press '+d.hot+' to save your first clip.')
}
function renderCapture(d){
 const phase=capturePhase(d),canKeep=canSave(d),hasKey=d.hot==='F'+d.cfg.key;
 const labels={
  error:L('Aufnahmefehler','Capture error'),waiting:L('Warte auf Spiel','Waiting for game'),paused:L('Pausiert','Paused'),
  recovering:L('Verbinde erneut …','Reconnecting…'),starting:L('Startet …','Starting…'),ready:L('Clip bereit','Ready to clip'),idle:L('Automatik an','Auto capture on')
 };
 if(document.body.dataset.capture!==phase)document.body.dataset.capture=phase;
 document.body.classList.toggle('captureError',phase==='error');
 text('state',labels[phase]);
 let display=d.game?L('Spiel erkannt','Game detected'):L('Automatische Spielerkennung','Automatic game detection');
 if(phase==='error')display=!d.game?L('Aufnahme nicht verfügbar','Capture unavailable'):L('Spiel erkannt · Aufnahme nicht verfügbar','Game detected · Capture unavailable');
 else if(phase==='waiting')display=L('Spiel erkannt · Im Hintergrund','Game detected · In background');
 else if(phase==='recovering')display=L('Bild unterbrochen','Video interrupted');
 else if(phase==='paused')display=L('Spielerkennung aus','Game detection off');
 else if(d.monitorApi==='OBS')display=L('Integrierte Spielaufnahme','Built-in game capture');
 else if(d.monitorApi)display=d.monitorApi+L(' · Aufnahme des Spielmonitors',' · Game display capture');
 else if(d.demo)display=L('Testbild','Test pattern');
 else if(d.active&&!d.game)display=L('Ganzer Bildschirm','Entire display');
 text('display',display);
 const shortcut=hasKey&&(canKeep||phase==='idle'&&d.available&&!d.game&&!d.demo);
 show('key',shortcut);text('key',shortcut?d.hot:'');
 const length=shortcut&&phase!=='recovering';
 show('seconds',length);text('seconds',length?d.cfg.seconds+L(' Sekunden',' seconds'):'');
 let hint=L('speichert bis zu','saves up to');
 if(phase==='waiting')hint=L('Zurück ins Spiel, um die Aufnahme fortzusetzen.','Return to the game to resume capture.');
 else if(phase==='error')hint=d.available?L('Clips sind wieder möglich, sobald ein Bild ankommt.','Clips will be available when video resumes.'):L('Prüfe die Aufnahmevoraussetzungen.','Check the capture requirements.');
 else if(phase==='paused')hint=L('Setze die Automatik fort, um Clips zu speichern.','Resume auto capture to save clips.');
 else if(d.full)hint=L('Rift speichert deine Clips …','Saving your clips…');
 else if(phase==='recovering')hint=canKeep?(hasKey?L('speichert den bisherigen Puffer','saves the buffered video'):L('Du kannst den bisherigen Puffer noch speichern.','You can still save the buffered video.')):L('Rift stellt die Aufnahme automatisch wieder her.','Rift is reconnecting automatically.');
 else if(phase==='starting')hint=L('Warte auf das erste Bild …','Waiting for the first frame…');
 else if(!d.available)hint=L('Aufnahme nicht verfügbar.','Capture unavailable.');
 else if(!shortcut)hint=d.demo&&!d.active?L('Starte den Test mit einem Testbild.','Start the test with a video pattern.'):L('Nutze „Clip speichern“ für deine Aufnahme.','Use Save clip to keep your recording.');
 text('saveIntro',hint)
}
function update(d){
 const first=statusData==null,changed=first||statusData.active!==d.active||statusData.hot!==d.hot||statusData.paused!==d.paused||statusData.cfg.lang!==d.cfg.lang||statusData.game!==d.game;
 const hintChanged=first||['ready','waitingForWindow','captureFailed','recovering','full','available'].some(k=>statusData[k]!==d[k]);
 statusData=d;const c=d.cfg;
 if(first){each('.version',el=>el.textContent='v'+d.version);window.applyLanguage(c.lang);heading();document.body.classList.add('ready');populate(c);if(!c.onboarded&&!d.active)openSetup()}
 if(changed){
  heading();text('copyLabel',L('Original kopieren','Copy original'));
  text('setupAgainLabel',L('Sprache & Setup','Language & setup'));
  text('vidLabel',L('Clip-Qualität','Clip quality'));text('deskLabel',L('Desktop-Modus','Desktop mode'));
  text('clipLength',L('Clip-Länge','Clip length'));text('backLabel',L('Hintergrund','Background'));
  text('bgLabel',L('Beim Schließen im Tray lassen','Minimize to tray on close'));
  text('loginLabel',L('Mit Windows starten','Launch with Windows'));
  text('alertLabel',L('Hinweise im Spiel anzeigen','Show in-game notifications'));
  text('bufLabel',L('Clip-Länge','Clip length'));
  text('trashTab',L('Papierkorb','Trash'));
  $('query').placeholder=L('Clips oder Spiele suchen …','Search clips or games…');
  $('actionMore').title=L('Spiele verwalten','Manage games');$('rename').title=L('Umbenennen','Rename');
  $('setupAgain').disabled=d.active;
  if(page=='mixer')drawMixer()
 }
 if(first||changed||page==='settings'||!$('updateDot').hidden||d.update?.status==='ready'||d.update?.status==='available')updatePanel(d);
 mixerStatus(d);
 renderCapture(d);
 const title=d.demo?L('Testmodus','Test mode'):d.paused?L('Aufnahme pausiert','Capture paused'):d.game||(d.active?L('Bildschirm ','Display ')+(c.display+1):L('Warte auf ein Spiel','Waiting for a game'));
 if($('gameName').textContent!==title)$('gameName').textContent=title;
 $('gameName').title=title;
 text('time',d.active||d.game?Math.min(c.seconds,Math.floor(d.duration))+' / '+c.seconds+' s':c.seconds+' s');
 $('progress').style.width=Math.min(100,d.duration/c.seconds*100)+'%';
 text('quality',(c.height?c.height+'p':'Nativ')+' · '+c.fps+' FPS');
 text('systemLabel',L('Spielton','Game audio'));
 const audioName={game:L('Nur Spiel','Game only'),discord:L('Spiel + Discord','Game + Discord'),pc:L('Gesamter PC','All PC audio'),custom:L('Ausgewählte Apps','Selected apps'),off:L('Aus','Off')}[c.audio_mode];
 text('systemLabel','Audio');
 const gain0=Math.max(d.levels[0]*c.gains[0],d.levels[1]*c.gains[1])/100;
 text('desktopState',d.demo?L('Testbild','Test pattern'):d.active&&d.ready&&c.audio_mode!='off'&&!d.connected[0]&&!d.connected[1]?L('Fehlt','Missing'):audioName);
 text('micState',c.mic&&!d.demo?(d.ready&&!d.connected[2]?L('Fehlt','Missing'):c.gains[2]===0?L('Stumm','Muted'):L('An','On')):L('Aus','Off'));
 for(const [id,val] of [['micLevel',d.levels[2]*c.gains[2]/100],['sysLevel',gain0]]){
   const el=$(id);el.hidden=id=='sysLevel'&&!d.active;
   Array.from(el.children).forEach((bar,n)=>bar.classList.toggle('live',n<Math.ceil(Math.sqrt(val)*12)))
 }
 const retry=d.captureFailed&&d.available;
 show('retryGame',retry);text('retryLabel',L('Erneut versuchen','Retry'));
 show('start',!d.active&&(d.demo||d.paused));show('gameBtn',!d.active&&!d.demo&&!d.paused&&!retry);show('save',d.active);
 show('stop',!d.paused&&(!d.demo||d.active));show('actionMore',!d.demo&&(!!d.active||d.paused||retry));
 text('gameAction',d.game?L('Spiele verwalten','Manage games'):L('Spiel hinzufügen','Add game'));text('startLabel',d.demo?L('Test starten','Start test'):L('Automatik fortsetzen','Resume auto capture'));
 text('stopLabel',d.demo?L('Stoppen','Stop'):L('Pausieren','Pause'));
 $('start').disabled=!d.available;
 $('save').disabled=!canSave(d);
 text('saveLabel',d.waitingForWindow?L('Warte auf Bild','Waiting for video'):d.saving?L('Speichert …','Saving…'):d.recovering?(d.ready?L('Puffer speichern','Save buffer'):L('Verbinde erneut …','Reconnecting…')):d.ready?L('Clip speichern','Save clip'):L('Startet …','Starting…'));
 show('warn',d.warnings.length>0);$('warn').querySelector('span').textContent=d.warnings.join('\n').slice(0,640);
 const stats=[];
 if(d.active){stats.push((d.encoder||'Initialisierung …').replace(/^OBS · /, 'libobs · '),(d.bytes/1e6).toFixed(1)+L(' MB Videopuffer',' MB video buffer'),(d.activeRate||c.mbps||autoRate(c))+L(' Mbit/s',' Mbps'))}
 if(d.waitingForWindow&&d.lastFullscreen){
   const [span,bytes,armed,api]=d.lastFullscreen;
   stats.push(L('Letzter Vollbildpuffer','Last fullscreen buffer')+' · '+(api==='OBS'?L('Spielaufnahme','Game capture'):api==='Window'?L('Fenster','Window'):api)+' · '+span.toFixed(1)+' s · '+(bytes/1e6).toFixed(1)+' MB · '+(armed?'F'+c.key:L('Taste belegt','Key busy'))+L(' · geleert',' · cleared'))
 }
 if(d.saved)stats.push(d.saved);
 show('stats',!!stats.length);$('stats').querySelector('span').textContent=stats.join('   ·   ');
 if(page==='settings')budget();show('lock',d.active);text('lock',L('Änderungen an der Aufnahme starten den Clip-Puffer neu.','Changing capture settings resets the clip buffer.'));
 if(changed){
 text('shortcutInfo',d.toggle?L('Strg + Umschalt + F8 pausiert die Automatik oder setzt sie fort.','Ctrl + Shift + F8 pauses and resumes automatic capture.'):'Strg + Umschalt + F8 ist bereits belegt.');
 }
 if(changed&&page==='home'||(changed||hintChanged)&&(page==='home'||page==='library')&&!$('empty').hidden)draw();
 $('render').disabled=d.exporting;
 if($('render').dataset.exporting!==String(d.exporting)){
 $('render').dataset.exporting=d.exporting;$('render').innerHTML=icon('export')+(d.exporting?L('Export läuft …','Exporting…'):L('Exportieren','Export'))}
}
let sources={windows:[],catalog:[]};
function gameDialog(){
 text('gamesTitle',L('Spiele verwalten','Manage games'));
 text('gamesIntro',L('Rift erkennt Spiele automatisch. Fehlt ein Spiel, wähle seine EXE. Im Vollbild kann Rift den Spielmonitor mit sichtbaren Hinweisen und Overlays aufnehmen. Bei Fokusverlust wird der Vollbildpuffer geleert.','Rift detects games automatically. If a game is missing, choose its EXE. In fullscreen, Rift may capture the game display including notifications and overlays. Losing focus clears the fullscreen buffer.'));
 text('pickLabel',L('Spiel auswählen','Select game'));text('ruleBlock',L('Ausschließen','Exclude'));text('ruleAdd',L('Als Spiel hinzufügen','Add as game'));
 text('openScreen',L('Ganzen Bildschirm aufnehmen …','Capture entire screen…'));
 $('openScreen').disabled=statusData.active;
 $('gameSelect').showModal();show('ruleAlert',false);fillGames();cmd('games');
}
$('gameBtn').onclick=$('actionMore').onclick=$('manageGames').onclick=gameDialog;
$('ruleDone').onclick=()=>$('gameSelect').close();$('readGames').onclick=()=>cmd('games');
function fillGames(){
 const cfg=statusData.cfg;
 const select=$('ruleSource'),old=select.value;
 select.replaceChildren(new Option(L('Spiel auswählen …','Choose a game…'),''));
 const groups=[[L('Geöffnete Programme','Open apps'),sources.windows.map(f=>[f,f])],[L('Bekannte Spiele','Known games'),sources.catalog.map(([f,g])=>[f,g+' · '+f])]];
 for(const [label,items] of groups){
 const group=document.createElement('optgroup');group.label=label;
 for(const [exe,title] of items)group.append(new Option(title,exe));select.append(group)
 }
 select.value=old||'';
 const rules=[...cfg.extra.map(f=>[f,true]),...cfg.blocked.map(f=>[f,false])];
 text('gameCount',rules.length?L('Eigene Regeln','Custom rules'):L('Keine eigenen Regeln','No custom rules'));
 $('rules').replaceChildren(...rules.map(([file,on])=>{
  const line=document.createElement('div');line.className='line';const label=document.createElement('span');label.textContent=file;label.style.flex=1;
  const badge=document.createElement('small');badge.textContent=on?L('Hinzugefügt','Added'):L('Ausgeschlossen','Excluded');if(!on)badge.className='banned';
  const remove=document.createElement('button');remove.innerHTML=icon('x');remove.title=L('Regel löschen','Clear rule');remove.onclick=()=>rule(0,file);
  line.append(label,badge,remove);return line
 }));
}
function rule(type,file=$('ruleSource').value){
 if(!file){text('ruleAlert',L('Wähle zuerst ein Programm.','Select an app first.'));show('ruleAlert',true);return}
 let cfg=structuredClone(statusData.cfg);for(const field of ['blocked','extra'])cfg[field]=cfg[field].filter(f=>f.toLowerCase()!=file.toLowerCase());
 if(type)cfg[type==1?'extra':'blocked'].push(file);
 $('gameSelect').close();cmd('settings',{cfg})
}
$('ruleAdd').onclick=()=>rule(1);$('ruleBlock').onclick=()=>rule(-1);
$('openScreen').onclick=()=>{
 $('gameSelect').close();
 text('screenHead',L('Bildschirm aufnehmen?','Capture your display?'));
 text('screenInfo',L('Auch Chat, Browser und Benachrichtigungen auf Bildschirm ','Chats, browsers and notifications on display ')+(statusData.cfg.display+1)+L(' werden aufgenommen. Für Desktop-Ton wähle „Gesamter PC“ unter Audio. Mit „Pausieren“ beendest du die Aufnahme.',' will also be recorded. Choose All PC audio to include desktop sound. Pause ends this capture.'));
 text('screenCancel',L('Abbrechen','Cancel'));text('screenYes',L('Bildschirm aufnehmen','Capture display'));$('screenConfirm').showModal()
};
$('screenCancel').onclick=()=>$('screenConfirm').close();
$('screenYes').onclick=()=>{$('screenConfirm').close();cmd('desktop')};


// Clip titles and game names are untrusted metadata. Render them as text.
function stamp(f){
 const d=+f.slice(11,13),m=+f.slice(9,11),y=f.slice(5,9);
 const month=L(['Jan','Feb','Mär','Apr','Mai','Jun','Jul','Aug','Sep','Okt','Nov','Dez'],['Jan','Feb','Mar','Apr','May','Jun','Jul','Aug','Sep','Oct','Nov','Dec'])[m-1];
 return d+L('. ',' ')+month+' '+y+' · '+f.slice(14,16)+':'+f.slice(16,18)+':'+f.slice(18,20)
}
function prettyMB(n){
 const gb=n>=1e9;
 return (n/(gb?1e9:1e6)).toLocaleString(L('de-DE','en-GB'),{minimumFractionDigits:1,maximumFractionDigits:1})+(gb?' GB':' MB')
}
function clock(n){n=Math.round(n);return Math.floor(n/60)+':'+String(n%60).padStart(2,'0')}
function nameOf(c){return c.title||c.game||(c.file.endsWith('-cut.mp4')?'Export':L('Aufnahme','Recording'))}
function resolution(c){return c.width+' × '+c.height+(c.fps?' · '+c.fps+' FPS':'')}
function trashLabel(c){return c.trashed?L('Wiederherstellen','Restore'):L('In den Papierkorb','Move to trash')}
function moveToTrash(c){
 cmd('trash',{file:c.file});
 toast(c.trashed?L('Wiederhergestellt','Restored'):L('Im Rift-Papierkorb · Datei bleibt auf dem PC','Moved to Rift trash · File kept on disk'))
}
function menu(c,x,y,anchor){
 const m=$('clipMenu');
 if(m.matches(':popover-open'))m.hidePopover();
 menuTarget=c;text('trashLabel',trashLabel(c));
 $('menuTrash').innerHTML=icon(c.trashed?'undo':'trash')+$('trashLabel').outerHTML;
 $('menuTrash').classList.toggle('restore',!!c.trashed);
 m.showPopover();
 m.style.left=Math.max(6,Math.min(x-(anchor?m.offsetWidth:0),innerWidth-m.offsetWidth-12))+'px';
 m.style.top=Math.max(6,y+m.offsetHeight+12>innerHeight?(anchor?anchor.top:y)-m.offsetHeight-4:y+4)+'px';
 m.querySelector('button').focus({preventScroll:true})
}
for(const [id,run] of Object.entries({menuEdit:c=>openClip(c),menuRename:c=>rename(c),menuCopy:c=>cmd('copy',{file:c.file}),menuTrash:c=>moveToTrash(c)})){
 $(id).onclick=()=>{$('clipMenu').hidePopover();if(menuTarget)run(menuTarget)}
}
$('clipMenu').onkeydown=ev=>{
 if(!['ArrowDown','ArrowUp'].includes(ev.key))return;
 const buttons=Array.from($('clipMenu').children),i=buttons.indexOf(document.activeElement);
 ev.preventDefault();buttons[(i+buttons.length+(ev.key==='ArrowDown'?1:-1))%buttons.length].focus()
};
function gameNav(games,items){
 const key=JSON.stringify(games);
 if($('gameList').dataset.key!==key){
  $('gameList').dataset.key=key;
  $('gameList').replaceChildren(...games.map((g,i)=>{
   const b=document.createElement('button');b.dataset.game=g;b.title=g;b.setAttribute('translate','no');
   const mark=document.createElement('i');mark.textContent=g.trim().split(/\s+/).slice(0,2).map(s=>Array.from(s)[0]).join('').toUpperCase();
   mark.style.setProperty('--color',[265,197,158,28,338][i%5]);
   const s=document.createElement('span');s.textContent=g;
   b.append(mark,s);b.onclick=()=>browse('all',g);return b
  }))
 }
 show('gameGroup',games.length>0);
 text('navTotal',String(items.length));text('navFav',String(items.filter(c=>c.favorite).length));
 text('disk',prettyMB(library.reduce((total,c)=>total+c.bytes,0))+L(' belegt',' used'))
}

// Scrub a single muted, paused video. Delay decoding until the pointer
// stays on the image, then coalesce requests and release it on exit.
let hover=null;
function endScrub(){
 if(!hover)return;
 const {host,player,delay,seek,bar,label}=hover;hover=null;
 clearTimeout(delay);clearTimeout(seek);host.classList.remove('scrubbing');
 if(player){
  player.onloadedmetadata=player.onseeked=player.onerror=null;
  player.removeAttribute('src');player.load();player.remove();bar.remove();label.remove()
 }
}
function beginScrub(host,c,e){
 if(e.pointerType==='touch'||matchMedia('(prefers-reduced-motion: reduce)').matches)return;
 endScrub();
 const r=host.getBoundingClientRect();
 const state={host,position:0,player:null,at:-1};
 hover=state;
 function seek(){
  if(hover!==state||!state.player||state.player.seeking||state.player.readyState<1)return;
  const t=state.position*Math.max(0,c.duration-1/(c.fps||30));
  if(Math.abs(t-state.at)<1/(c.fps||30))return;
  state.at=t;state.player.currentTime=t
 }
 function schedule(){
  if(!state.seek)state.seek=setTimeout(()=>{state.seek=0;seek()},80)
 }
 function update(){
  state.bar.style.transform='scaleX('+state.position+')';
  state.label.textContent=clock(state.position*c.duration)
 }
 state.move=event=>{
  state.position=Math.min(1,Math.max(0,(event.clientX-r.left)/r.width));
  if(state.player){update();schedule()}
 };
 state.move(e);
 state.delay=setTimeout(()=>{
  if(hover!==state||!host.isConnected||document.hidden||page==='edit')return;
  const player=state.player=document.createElement('video');player.muted=true;player.playsInline=true;player.preload='metadata';
  const label=state.label=document.createElement('span');label.className='seekStamp';
  const bar=state.bar=document.createElement('i');bar.className='seekProgress';
  player.onloadedmetadata=seek;
  player.onseeked=()=>{if(hover===state){host.classList.add('scrubbing');schedule()}};
  player.onerror=()=>{if(hover===state)endScrub()};
  update();player.src='/media/'+c.file;host.append(player,bar,label)
 },300)
}
document.addEventListener('visibilitychange',()=>{if(document.hidden)endScrub()});
window.addEventListener('blur',endScrub);

function card(c){
 const el=document.createElement('article');el.className='clip';el.tabIndex=0;
 el.dataset.file=c.file;el.setAttribute('translate','no');
 const name=nameOf(c),date=stamp(c.file);
 el.setAttribute('aria-label',name+', '+date);
 el.innerHTML='<div class="poster">'+(c.thumb?'<img loading="lazy" alt="" draggable="false">':icon('video'))+
   '<span class="play">'+icon('play')+'</span><span class="duration"></span>'+
   (c.file.endsWith('-cut.mp4')?'<span class="tag">Export</span>':'')+'</div>'+
   '<button class="heart">'+icon('star')+'</button>'+
   '<div class="clipFooter"><strong></strong><small class="date"></small></div>'+
   '<div class="spec"><span></span><small></small></div>'+
   '<div class="quick"><button class="icon copy"></button><button class="icon more">'+icon('more')+'</button></div>';
 const q=sel=>el.querySelector(sel);
 const edit=document.createElement('button');edit.className='btn openEdit';
 edit.innerHTML=icon('cut');edit.append(L('Clip bearbeiten','Edit clip'));edit.onclick=()=>openClip(c);q('.quick').prepend(edit);
 if(c.thumb){
  const img=q('img');
  img.onerror=()=>{img.insertAdjacentHTML('afterend',icon('video'));img.remove()};
  img.src='/thumb/'+c.file
 }
 const poster=q('.poster');
 poster.onpointerenter=e=>beginScrub(poster,c,e);
 poster.onpointermove=e=>{if(hover?.host===poster)hover.move(e);else if(!e.buttons)beginScrub(poster,c,e)};
 poster.onpointerleave=()=>{if(hover?.host===poster)endScrub()};
 q('.duration').textContent=clock(c.duration);
 q('strong').textContent=name;q('strong').title=name;
 q('.date').textContent=date;
 q('.spec span').textContent=(c.title&&c.game?c.game+' · ':'')+c.height+'p'+(c.fps?' · '+c.fps+' FPS':'');
 q('.spec small').textContent=prettyMB(c.bytes);
 q('.spec').title=(c.game?c.game+' · ':'')+resolution(c)+' · '+prettyMB(c.bytes);
 q('.heart').classList.toggle('fav',c.favorite);q('.heart').setAttribute('aria-pressed',String(!!c.favorite));
 q('.heart').title=c.favorite?L('Aus Favoriten entfernen','Remove from favorites'):L('Favorit','Favorite');
 q('.heart').onclick=()=>cmd('favorite',{file:c.file});
 q('.copy').title=c.trashed?trashLabel(c):L('MP4 kopieren','Copy MP4');
 q('.copy').innerHTML=icon(c.trashed?'undo':'copy');
 q('.copy').onclick=()=>c.trashed?moveToTrash(c):cmd('copy',{file:c.file});
 q('.more').title=L('Weitere Aktionen','More actions');q('.more').setAttribute('aria-haspopup','true');
 q('.more').onclick=()=>{const r=q('.more').getBoundingClientRect();menu(c,r.right,r.bottom,r)};
 el.onclick=e=>{if(!e.target.closest('button'))openClip(c)};
 el.oncontextmenu=e=>{e.preventDefault();menu(c,e.clientX,e.clientY)};
 el.onkeydown=e=>{
  if(e.target!==el)return;
  if(e.key==='Enter'||e.key===' '){e.preventDefault();openClip(c);return}
  if(e.key==='F2'){e.preventDefault();rename(c);return}
  const cols=layout==='list'?1:getComputedStyle($('clips')).gridTemplateColumns.split(' ').length;
  const by={ArrowLeft:-1,ArrowRight:1,ArrowUp:-cols,ArrowDown:cols}[e.key];
  if(by){e.preventDefault();const siblings=Array.from($('clips').children);siblings[siblings.indexOf(el)+by]?.focus()}
 };
 return el
}
function draw(){
 endScrub();
 const home=page==='home',items=library.filter(c=>!c.trashed);
 const query=$('query').value.toLocaleLowerCase().trim(),by=$('byGame');
 const games=[...new Set(items.map(c=>c.game).filter(Boolean))].sort((a,b)=>a.localeCompare(b));
 gameNav(games,items);
 const game=by.value;
 by.replaceChildren(new Option(L('Alle Spiele','All games'),''),...games.map(g=>new Option(g,g)));
 by.value=games.includes(game)?game:'';
 heading();
 if(page==='edit'&&current){
  const c=library.find(c=>c.file===current.file);
  if(c){current.title=c.title;current.favorite=c.favorite;editorHeader(c)}
  return
 }
 if(!home&&page!=='library')return;
 let list=(!home&&filter==='trash')?library.filter(c=>c.trashed):items;
 if(!home){
  if(query)list=list.filter(c=>[c.title,c.file,c.game,stamp(c.file)].join(' ').toLocaleLowerCase().includes(query));
  if(by.value&&filter!=='trash')list=list.filter(c=>c.game===by.value);
  if(filter==='favorite')list=list.filter(c=>c.favorite);
  if(filter==='export')list=list.filter(c=>c.file.endsWith('-cut.mp4'));
  const order=$('sort').value;
  if(order==='old')list.reverse();
  if(order==='large')list.sort((a,b)=>b.bytes-a.bytes);
  if(order==='long')list.sort((a,b)=>b.duration-a.duration)
 }
 text('count',String(list.length));text('libhead',home?L('Letzte Clips','Recent clips'):L('Clips','Clips'));
 show('all',home&&items.length>0);show('empty',!list.length);show('clips',list.length>0);
 const searching=!home&&!!(query||by.value&&filter!=='trash'),filtered=!home&&filter!=='all';
 text('emptyTitle',searching?L('Keine Treffer','No matches'):filtered?(filter==='favorite'?'Noch keine Favoriten':filter==='trash'?L('Papierkorb ist leer','Trash is empty'):'Noch keine Exporte'):'Noch keine Clips');
 text('emptyText',searching?L('Ändere den Suchbegriff oder den Spielfilter.','Change your search or game filter.'):filtered?(filter==='favorite'?'Markiere einen Clip mit dem Stern.':filter==='trash'?L('Ausgeblendete Clips lassen sich hier wiederherstellen.','Restore hidden clips here.'):'Öffne einen Clip und exportiere einen Ausschnitt.'):emptyHint(statusData));
 queue=list;
 const shown=home?list.slice(0,6):list,focused=document.activeElement.closest('.clip')?.dataset.file;
 $('clips').classList.toggle('pair',shown.length<=2);
 $('clips').replaceChildren(...shown.map(card));
 if(focused)focusCard(focused)
}

let audioDraft,sourceList={apps:[],inputs:[],outputs:[]};
function initMixer(){
 audioDraft=structuredClone(statusData.cfg);
 drawMixer();cmd('apps')
}
function drawMixer(){
 if(!audioDraft)return;
 const c=audioDraft,mode=c.audio_mode,app=mode=='custom';
 const presets=[
 ['game','game',L('Nur Spiel','Game only'),L('Ohne andere Apps','No other apps')],
 ['discord','chat',L('Spiel + Discord','Game + Discord'),L('Mit Voicechat','With voice chat')],
 ['pc','sound',L('Gesamter PC','All PC audio'),L('Alle hörbaren Apps','All playing apps')],
 ['custom','tune',L('Eigene Apps','Custom apps'),L('Bis zu zwei Quellen','Up to two sources')]
 ];
 text('reloadLabel',L('Quellen aktualisieren','Refresh sources'));text('audioApply',L('Übernehmen','Apply'));
 text('whatLabel',L('Was soll im Clip zu hören sein?','What should be in your clip?'));
 text('noSound',mode=='off'?L('Spielton aus · Einschalten','Game audio off · Enable'):L('Ohne Spielton','No game audio'));
 text('levelsTitle',L('Lautstärke & Mikrofon','Volume & microphone'));
 text('sourceHelp',statusData.active?L('Live-Pegel · neue Quellen starten den Puffer neu','Live levels · changing sources resets the buffer'):L('Pegel erscheinen im Spiel','Levels appear in game'));
 text('advancedLabel',L('Spuren und Namen','Tracks and names'));
 text('keepTitle',L('Originalspuren behalten','Keep separate audio tracks'));
 text('keepText',L('So kannst du einzelne Stimmen und das Spiel nachträglich im Editor anpassen.','Adjust the game and voice chat separately in the editor.'));
 text('mixHint',L('0 % lässt die Spur aus der Datei weg. Beim Export bleibt nur dein gewählter Mix.','At 0% the track is omitted. Exports contain only your chosen mix.'));
 $('separate').checked=c.separate;
 $('modeList').replaceChildren(...presets.map(([kind,svg,title,desc])=>{
 const b=document.createElement('button');b.title=desc;b.dataset.mode=kind;b.setAttribute('aria-pressed',String(kind==mode));
 b.className=kind==mode?'selected':'';b.innerHTML=icon(svg)+'<div><strong></strong><small></small></div>';
 b.querySelector('strong').textContent=title;b.querySelector('small').textContent=desc;
 b.onclick=()=>{chooseMode(kind)};return b
 }));
 const slots=mode=='off'?[2]:['game','pc'].includes(mode)?[0,2]:[0,1,2];
 $('sourceNames').replaceChildren();
 $('channels').replaceChildren(...slots.map(i=>{
 const mic=i===2,isApp=app&&!mic,isDevice=mic||mode=='pc';
 const name=mic?L('Mikrofon','Microphone'):isApp?'App '+(i+1):i===1?'Discord':mode=='pc'?L('PC-Ton','PC audio'):L('Spiel','Game');
 const row=document.createElement('div');row.className='sourceLine';
 row.innerHTML='<div class="sourceName"><span>'+icon(mic?'mic':i===1?'chat':isDevice?'sound':'game')+'</span><div><strong></strong><small></small></div></div><div class="slider"><input class="gain" type="range" min="0" max="200" value="100" step="1"><div class="bar"><i id="meter'+i+'"></i></div></div><span class="pct"></span>';
 const get=q=>row.querySelector(q),gain=get('.gain'),sub=get('.sourceName small');
 get('strong').textContent=name;gain.setAttribute('aria-label',name);
 const lab=document.createElement('label'),alias=document.createElement('input');alias.type='text';alias.placeholder=name;alias.value=c.names[i];alias.maxLength=32;alias.oninput=()=>c.names[i]=alias.value;
 lab.append(name,alias);$('sourceNames').append(lab);
 if(isDevice||isApp){
  const select=document.createElement('select');select.className='source';select.setAttribute('aria-label',name);sub.replaceWith(select);
  if(isApp){
   select.add(new Option(L('App auswählen …','Choose app…'),''));
   const all=sourceList.apps;
   for(const [appname,pid] of all){
    let dupe=all.filter(a=>a[0]==appname).length>1;
    const o=new Option(appname+(dupe?' · '+pid:''),pid);o.dataset.app=appname;select.add(o)
   }
   if(c.apps[i]){
    const found=all.filter(a=>a[0].toLowerCase()==c.apps[i].toLowerCase());
    if(found.length==1)c.app_ids[i]=found[0][1];
    if(found.some(a=>a[1]==c.app_ids[i]))select.value=c.app_ids[i];
    else{const o=new Option(c.apps[i]+L(' · inaktiv',' · inactive'),'offline');o.dataset.app=c.apps[i];select.add(o);select.value='offline'}
   }
   select.onchange=()=>{c.apps[i]=select.selectedOptions[0].dataset.app||'';c.app_ids[i]=+select.value||0;sync()}
  }else{
   const k=mic?1:0;select.add(new Option(L('Windows-Standard','Windows default'),''));
   for(const [device,title] of mic?sourceList.inputs:sourceList.outputs)select.add(new Option(title,device));
   if(c.devices[k]&&!Array.from(select.options).some(o=>o.value===c.devices[k]))select.add(new Option(L('Gerät nicht verfügbar','Device unavailable'),c.devices[k]));
   select.value=c.devices[k];select.onchange=()=>c.devices[k]=select.value;
  }
 }else{
  sub.textContent=i===0?(statusData.game||L('Automatisch erkannt','Detected automatically')):L('Discord vor dem Spiel öffnen','Open Discord before the game')
 }
 let toggle=document.createElement(mic?'input':'button');
 if(mic){toggle.type='checkbox';toggle.checked=c.mic;toggle.setAttribute('aria-label',name);toggle.onchange=()=>{c.mic=toggle.checked;sync()}}
 else{toggle.className='mute';let last=c.gains[i]||100;toggle.onclick=()=>{if(c.gains[i]){last=c.gains[i];c.gains[i]=0}else c.gains[i]=last;sync()}}
 row.append(toggle);
 function sync(){
  const enabled=mic?c.mic:isApp?!!c.apps[i]:true;
  row.classList.toggle('off',!enabled);
  gain.value=c.gains[i];get('.pct').textContent=enabled?c.gains[i]+' %':L('Aus','Off');
  gain.disabled=!enabled;
  if(!mic){toggle.innerHTML=icon(c.gains[i]?'sound':'x');toggle.title=c.gains[i]?L('Stumm','Mute'):L('Ton an','Unmute');toggle.disabled=!enabled;toggle.style.color=c.gains[i]?'':'#ff8686'}
 }
 gain.oninput=()=>{c.gains[i]=+gain.value;sync()};sync();return row
 }));
 mixerStatus(statusData)
}
function chooseMode(kind){
 const c=audioDraft;
 if(c.audio_mode!==kind){
  c.audio_mode=kind;c.names[0]='';c.names[1]='';c.gains[0]=100;c.gains[1]=100;
  c.app_mode=kind==='custom';c.desktop=kind==='pc';
  drawMixer()
 }
}
$('noSound').onclick=()=>chooseMode(audioDraft.audio_mode==='off'?'game':'off');
$('separate').onchange=()=>audioDraft.separate=$('separate').checked;
$('reloadAudio').onclick=()=>cmd('apps');
$('saveAudio').onclick=()=>{
 const c=audioDraft;
 if(c.audio_mode=='custom'&&c.apps[0]&&c.apps[0].toLowerCase()==c.apps[1].toLowerCase()){toast(L('Wähle zwei verschiedene Anwendungen.','Pick different apps.'),true);return}
 if(c.audio_mode=='custom'&&!c.apps.some(Boolean)){toast(L('Wähle mindestens eine App.','Choose at least one app.'),true);return}
 cmd('settings',{cfg:c})
};
function mixerStatus(d){
 if(page!='mixer'||!audioDraft)return;
 for(let i=0;i<3;i++){
 const bar=$('meter'+i);if(!bar)continue;
 const val=d.levels[i]*audioDraft.gains[i]/100;
 const db=val>0?20*Math.log10(val):-Infinity;
 bar.style.width=Math.max(0,Math.min(100,(60+db)*100/60))+'%';
 bar.title=db<-60?'−∞ dB':db.toFixed(1)+' dB'
 }
}
let stems=[],sounds=[],audioContext,listenToken=0,listening=false;
function stopListen(){
 listenToken++;for(const a of sounds){try{a.stop()}catch{}}
 sounds=[];listening=false;$('listen').innerHTML=icon('play')+'Mix vorhören';
}
function resetEditor(){
 stopListen();stems=[];if(audioContext){audioContext.close().catch(()=>{});audioContext=null}
 $('strips').replaceChildren();$('film').removeAttribute('src')
}
function settingsForExport(){
 const custom=+$('track').value===-2,anySolo=stems.some(s=>s.solo);
 const gains=[-1,-1,-1],offsets=[0,0,0];
 stems.forEach((s,i)=>{gains[i]=(s.mute||(anySolo&&!s.solo))?0:s.gain/100;offsets[i]=s.offset});
 return {gains:custom?gains:null,offsets}
}
function setCustom(){
 $('track').value='-2';volume();
 const cfg=settingsForExport();
 stems.forEach((s,i)=>{
 s.buttonM.classList.toggle('isMuted',s.mute);s.buttonS.classList.toggle('isSolo',s.solo);
 s.canvas.style.opacity=cfg.gains[i]>0?'1':'.26';
 if(s.node)s.node.gain.value=cfg.gains[i]*+$('volume').value/100
 });
}
function makeStems(c){
 const lbl=c.labels||[];
 stems=lbl.slice(1,4).map((label,i)=>{
 const el=document.createElement('div');el.className='stem';
 el.innerHTML=`<strong></strong><button class="btn mute">Stumm</button><button class="btn solo">Solo</button>
 <canvas class="wave" width="1000" height="58"></canvas>
 <div class="row adjust"><input type="range" min="0" max="200" value="100" step="1" aria-label="Spurlautstärke"><small>100 %</small><span>Versatz</span><input type="number" step="1" value="0" min="-500" max="500" aria-label="Zeitversatz in Millisekunden">ms</div>`;
 const q=sel=>el.querySelector(sel);
 q('strong').textContent=label;
 const s={gain:100,offset:0,mute:false,solo:false,buttonM:q('.mute'),buttonS:q('.solo'),canvas:q('canvas'),index:i+1};
 s.buttonM.onclick=()=>{s.mute=!s.mute;if(s.mute)s.solo=false;setCustom()};
 s.buttonS.onclick=()=>{s.solo=!s.solo;if(s.solo)s.mute=false;setCustom()};
 q('[type=range]').oninput=e=>{s.gain=+e.target.value;q('small').textContent=s.gain+' %';setCustom()};
 q('[type=number]').onchange=e=>{s.offset=Math.max(-500,Math.min(500,Math.round(+e.target.value||0)));e.target.value=s.offset;stopListen();setCustom()};
 $('strips').append(el);
 return s
 });
 show('stems',stems.length>0);

}
async function loadStem(s,c){
 if(s.loading)return s.loading;
 return s.loading=(async()=>{
 const r=await fetch('/audio'+s.index+'/'+c.file);
 if(!r.ok)throw Error('Spur nicht verfügbar');
 const a=new Float32Array(await r.arrayBuffer());
 if(c!==current)return;
 const b=new AudioBuffer({numberOfChannels:1,sampleRate:24000,length:a.length});
 b.copyToChannel(a,0);s.buffer=b;
 const g=s.canvas.getContext('2d');g.fillStyle=['#ad95ff','#50dfc9','#ff9e92'][s.index-1];
 const bin=Math.max(1,Math.floor(a.length/330));
 for(let k=0;k<330;k++){
 let max=0;for(let j=k*bin;j<Math.min(a.length,(k+1)*bin);j++)max=Math.max(max,Math.abs(a[j]));
 const size=Math.max(1,Math.min(55,Math.pow(max,.58)*68));
 g.fillRect(k*3+4,29-size/2,2,size);
 }
 })()
}
$('listen').onclick=async()=>{
 if(listening){stopListen();return}
 video.pause();stopListen();setCustom();
 const token=listenToken;
 try{
 listening=true;$('listen').innerHTML=icon('stop')+'Stopp';
 if(!audioContext)audioContext=new AudioContext();
 await audioContext.resume();
 await Promise.all(stems.map(s=>loadStem(s,current)));
 if(token!==listenToken)return;
 const ctx=audioContext,t0=ctx.currentTime+.05, len=to-from, cfg=settingsForExport();
 if(!cfg.gains.some(g=>g>0)||+$('volume').value==0){stopListen();toast('Alle Spuren sind stumm.');return}
 for(const [i,s] of stems.entries()){
  const a=ctx.createBufferSource(),node=ctx.createGain();s.node=node;
  node.gain.value=cfg.gains[i]*+$('volume').value/100;
  a.buffer=s.buffer;a.connect(node).connect(ctx.destination);
  let d=s.offset/1000;
  if(len>Math.abs(d)){a.start(t0+Math.max(0,d),from+Math.max(0,-d),len-Math.abs(d));sounds.push(a)}
 }
 setTimeout(()=>{if(token===listenToken)stopListen()},1000*len+80)
 }catch(e){if(token===listenToken){stopListen();toast('Hörprobe konnte nicht geladen werden.',true)}}
};
video.addEventListener('play',stopListen);



// Preserve small edit decisions while moving through a filtered collection.
// Decoded audio and video buffers never enter the drafts.
const drafts=new Map();
function rememberEdit(){
 if(!current)return;
 drafts.set(current.file,{from,to,position:video.currentTime,format:$('format').value,limit:$('limit').value,
  track:$('track').value,volume:$('volume').value,stems:stems.map(({gain,offset,mute,solo})=>({gain,offset,mute,solo}))})
}
function recallEdit(c){
 const draft=drafts.get(c.file);
 if(!draft)return;
 from=draft.from;to=draft.to;setRange();
 $('format').value=draft.format;$('limit').value=draft.limit;$('volume').value=draft.volume;
 stems.forEach((s,i)=>{
  const v=draft.stems[i];if(!v)return;Object.assign(s,v);
  const el=s.canvas.parentElement;
  el.querySelector('input[type=range]').value=v.gain;
  el.querySelector('small').textContent=v.gain+' %';el.querySelector('input[type=number]').value=v.offset
 });
 if(stems.length)setCustom();
 $('track').value=draft.track;volume();cropPreview();
 if(draft.position>0)video.currentTime=draft.position
}
$('clipPicker').addEventListener('beforetoggle',ev=>{
 if(ev.newState!=='open'||!current)return;
 const picker=$('clipPicker'),r=$('chooseClip').getBoundingClientRect();
 picker.style.left=Math.max(10,Math.min(innerWidth-372,r.left-110))+'px';picker.style.top=r.bottom+8+'px';
 $('choices').replaceChildren(...queue.map(c=>{
  const b=document.createElement('button');
  const cover=document.createElement('div');cover.className='mini';
  if(c.thumb){const img=document.createElement('img');img.alt='';img.loading='lazy';img.src='/thumb/'+c.file;cover.append(img)}
  const info=document.createElement('div'),name=document.createElement('strong'),meta=document.createElement('small');
  name.textContent=nameOf(c);meta.textContent=stamp(c.file)+' · '+clock(c.duration);info.append(name,meta);b.append(cover,info);
  if(current.file===c.file){b.classList.add('selected');b.setAttribute('aria-current','true');b.insertAdjacentHTML('beforeend',icon('check'))}
  else if(drafts.has(c.file))b.insertAdjacentHTML('beforeend',icon('pen'));
  b.onclick=()=>{picker.hidePopover();if(c.file!==current.file)openClip(c)};
  return b
 }))
});
$('clipPicker').addEventListener('toggle',ev=>{
 if(ev.newState==='open')$('choices').querySelector('.selected')?.focus()
});
$('clipPicker').onkeydown=ev=>{
 if(!['ArrowDown','ArrowUp'].includes(ev.key))return;
 const buttons=Array.from($('choices').children),i=buttons.indexOf(document.activeElement);
 ev.preventDefault();buttons[(i+buttons.length+(ev.key==='ArrowDown'?1:-1))%buttons.length]?.focus()
};

let dragging=null,animation=0,renameTarget=null;
function timecode(t){
 const ticks=Math.round(Math.max(0,t||0)*100);
 return clock(Math.floor(ticks/100))+'.'+String(ticks%100).padStart(2,'0')
}
function playhead(){
 const pos=Math.min(duration,video.currentTime||0);
 $('playhead').style.left=pos/Math.max(duration,.01)*100+'%';text('elapsed',timecode(pos));
 if(seeking&&pos>=to){seeking=false;video.pause();video.currentTime=to}
}
function playbackLoop(){
 cancelAnimationFrame(animation);playhead();
 if(current&&!video.paused)animation=requestAnimationFrame(playbackLoop)
}
function updateTransport(){
 const play=video.paused||video.ended;
 $('playPause').innerHTML=icon(play?'play':'pause');
 $('playPause').title=play?L('Abspielen','Play'):L('Pause','Pause');
 show('stagePlay',play&&!dragging)
}
function togglePlay(){
 if(!current)return;
 if(video.paused){seeking=false;video.play().catch(()=>{})}else video.pause()
}
function stepFrame(direction){
 video.pause();seeking=false;
 const fps=current?.fps||30;
 video.currentTime=Math.max(0,Math.min(duration,(Math.round(video.currentTime*fps)+direction)/fps));
 playhead()
}
function toggleCinema(){document.body.classList.toggle('cinema')}
function playVolume(){
 const silent=video.muted||video.volume===0;
 $('playSound').innerHTML=icon(silent?'muted':'sound');
 $('playSound').title=silent?L('Ton an','Unmute'):L('Stumm','Mute');
 $('playGain').value=silent?0:video.volume;
}
$('playSound').onclick=()=>{if(!video.volume){video.volume=1;video.muted=false}else video.muted=!video.muted;playVolume()};
$('playGain').oninput=e=>{video.volume=+e.target.value;video.muted=false;playVolume()};
$('playPause').onclick=$('stagePlay').onclick=video.onclick=togglePlay;
$('frameBack').onclick=()=>stepFrame(-1);$('frameNext').onclick=()=>stepFrame(1);
$('fullPlayer').onclick=toggleCinema;
video.ondblclick=toggleCinema;
video.addEventListener('play',()=>{updateTransport();playbackLoop()});
video.addEventListener('timeupdate',playhead);
video.onpause=()=>{seeking=false;updateTransport();playhead()};
video.onerror=()=>{if(current&&video.hasAttribute('src'))toast('Video nicht lesbar. Öffne die MP4 über den Clip-Ordner.',true)};
function point(e){
 const r=$('timeline').getBoundingClientRect();
 return Math.min(1,Math.max(0,(e.clientX-r.left)/r.width))*duration
}
function moveEdge(e){
 const t=point(e);
 show('timeTip',true);text('timeTip',timecode(t));
 const host=document.querySelector('.trim').getBoundingClientRect();
 $('timeTip').style.left=Math.max(40,Math.min(host.width-40,e.clientX-host.left))+'px';
 if(!dragging)return;
 if(dragging==='playhead'){video.currentTime=t;playhead()}else trim(dragging==='in',t)
}
$('timeline').onpointerdown=e=>{
 if(e.button!==0)return;
 dragging=e.target.dataset.edge||'playhead';$('timeline').setPointerCapture(e.pointerId);
 video.pause();seeking=false;show('stagePlay',false);
 if(dragging==='playhead')moveEdge(e)
};
$('timeline').onpointermove=moveEdge;
$('timeline').onpointerleave=()=>show('timeTip',false);
$('timeline').onlostpointercapture=()=>{dragging=null;show('timeTip',false);updateTransport()};
function rename(c){
 renameTarget=c;
 text('renameTitle',L('Clip benennen','Name clip'));text('renameHint',L('Der Dateiname bleibt erhalten. Leer lassen für den ursprünglichen Titel.','The filename stays the same. Leave blank for the original title.'));
 text('renameCancel',L('Abbrechen','Cancel'));text('renameYes',L('Speichern','Save'));
 $('renameText').value=c.title||'';$('renameDlg').showModal();$('renameText').select()
}
$('rename').onclick=()=>rename(current);
$('renameYes').onclick=()=>{if(renameTarget)cmd('rename',{file:renameTarget.file,title:$('renameText').value.trim()});$('renameDlg').close()};
$('renameCancel').onclick=()=>$('renameDlg').close();
$('renameText').onkeydown=e=>{if(e.key==='Enter'&&!e.isComposing)$('renameYes').click()};
function editorHeader(c){
 const i=queue.findIndex(item=>item.file===c.file);
 $('editTitle').textContent=nameOf(c);$('editTitle').title=nameOf(c);
 const meta=(c.title&&c.game?c.game+' · ':'')+stamp(c.file)+'  ·  '+resolution(c)+'  ·  '+prettyMB(c.bytes);
 $('meta').textContent=meta;$('meta').title=meta;
 $('editFav').classList.toggle('fav',!!c.favorite);$('editFav').setAttribute('aria-pressed',String(!!c.favorite));
 $('prevClip').disabled=i<=0;$('nextClip').disabled=i<0||i===queue.length-1;
 text('clipPosition',i<0?'1 / 1':(i+1)+' / '+queue.length)
}
function changeClip(delta){
 const i=queue.findIndex(c=>c.file===current.file);
 if(i>=0&&queue[i+delta])openClip(queue[i+delta])
}
$('prevClip').onclick=()=>changeClip(-1);$('nextClip').onclick=()=>changeClip(1);
function inspector(audio){
 for(const id of ['audio','export']){
  const active=(id==='audio')===audio;
  $(id+'Tab').classList.toggle('selected',active);$(id+'Tab').setAttribute('aria-pressed',String(active));show(id+'Panel',active)
 }
 if(!audio)stopListen();
 else for(const s of stems)loadStem(s,current).catch(()=>{s.loading=null})
}
$('exportTab').onclick=()=>inspector(false);$('audioTab').onclick=()=>inspector(true);
function cropPreview(){
 const box=$('stage'),vertical=$('format').value==='vertical';
 video.style.width=vertical?Math.min(box.clientWidth,box.clientHeight*9/16)+'px':'';
 video.style.height=vertical?Math.min(box.clientHeight,box.clientWidth*16/9)+'px':'';
 video.classList.toggle('cropped',vertical)
}
new ResizeObserver(cropPreview).observe($('stage'));
$('format').onchange=cropPreview;
function openClip(c){
 if(!c||!Number.isFinite(c.duration)||c.duration<=0){toast('Video nicht lesbar. Öffne die MP4 über den Clip-Ordner.',true);return}
 if(page!=='edit'){previous=page==='library'?'library':'home';libraryScroll=window.scrollY}
 else{rememberEdit();video.pause();resetEditor()}
 current=c;returnFocus=c.file;go('edit');editorHeader(c);
 duration=to=c.duration;from=0;seeking=false;setRange();text('totalTime',timecode(duration));text('elapsed','0:00.00');
 $('ruler').replaceChildren(...Array.from({length:9},(_,i)=>{
  const mark=document.createElement('span');mark.textContent=duration<12?timecode(duration*i/8):clock(duration*i/8);return mark
 }));
 $('format').value='keep';$('limit').value='0';cropPreview();
 const options=c.labels.map((name,i)=>new Option(name,i));if(c.tracks>1)options.push(new Option('Eigener Mix',-2));
 $('track').replaceChildren(...options,new Option('Stumm',-1));
 makeStems(c);$('film').src='/film/'+c.file+'?d='+duration;
 text('trackCount',String(stems.length||c.tracks));
 show('noTracks',!stems.length);
 text('noTracks',c.tracks?L('Dieser Clip hat nur eine Tonspur. Ihre Lautstärke stellst du unter Export ein.','This clip has one audio track. Adjust its volume under Export.'):L('Dieser Clip hat keinen Ton.','This clip has no audio.'));
 text('exportHint',L('Export erstellt eine Kopie. Dein Original bleibt erhalten.','Export saves a copy and keeps the original.'));
 $('volume').value=100;volume();inspector(false);$('exportPanel').scrollTop=$('audioPanel').scrollTop=0;
 video.src='/media/'+c.file;video.load();recallEdit(c);playVolume();updateTransport();video.play().catch(()=>updateTransport())
}
function setRange(){
 $('selection').style.left=(100*from/duration)+'%';$('selection').style.right=(100-100*to/duration)+'%';
 for(const [key,n] of [['in',from],['out',to]]){
  const v=$(key+'Val'),handle=document.querySelector('[data-edge="'+key+'"]');
  v.max=duration.toFixed(2);v.value=n.toFixed(2);
  handle.setAttribute('aria-valuenow',v.value);
  handle.setAttribute('aria-valuemin',key==='in'?0:from);handle.setAttribute('aria-valuemax',key==='in'?to:duration);
  handle.setAttribute('aria-valuetext',timecode(n))
 }
 text('span',timecode(to-from)+L(' ausgewählt',' selected'))
}
function trim(first,n){
 if(!Number.isFinite(n))return;
 stopListen();const dist=Math.min(duration,.07);
 if(first)from=Math.max(0,Math.min(n,to-dist));else to=Math.min(duration,Math.max(n,from+dist));
 seeking=false;video.pause();video.currentTime=first?from:Math.max(from,to-1/(current.fps||30));setRange();playhead()
}
for(const id of ['in','out']){
 const num=$(id+'Val');
 num.onchange=()=>{if(num.value==='')setRange();else trim(id==='in',+num.value)};
 num.onkeydown=e=>{if(e.key==='Enter')num.blur()};
 document.querySelector('[data-edge="'+id+'"]').onkeydown=e=>{
  if(e.key==='ArrowLeft'||e.key==='ArrowRight'){
   e.preventDefault();trim(id==='in',(id==='in'?from:to)+(e.key==='ArrowLeft'?-1:1)/(current.fps||30))
  }
 }
}
$('startHere').onclick=()=>trim(true,video.currentTime);
$('endHere').onclick=()=>trim(false,video.currentTime);
$('resetRange').onclick=()=>{stopListen();seeking=false;from=0;to=duration;setRange()};
$('preview').onclick=()=>{video.currentTime=from;seeking=true;video.play().catch(()=>{seeking=false});playbackLoop()};

function volume(){
 const mute=+$('track').value===-1;$('volume').disabled=mute;
 text('vol',mute?'–':$('volume').value+' %')
}
$('track').onchange=()=>{stopListen();volume()};
$('volume').oninput=()=>{volume();if(listening)setCustom()};
$('editFav').onclick=()=>cmd('favorite',{file:current.file});
$('editCopy').onclick=()=>{
 if(from>0||to<duration||(current.tracks>0&&+$('track').value!==0)||+$('volume').value!==100||$('format').value!='keep'||+$('limit').value!==0){
  toast(document.documentElement.lang==='en'?'Use Export to save the edited clip. The original includes all audio tracks.':'Für den bearbeiteten Clip nutze Exportieren. Das Original enthält alle Tonspuren.',true);return
 }
 cmd('copy',{file:current.file})
};
$('render').onclick=()=>{
 const t=+$('track').value;
 cmd('export',{file:current.file,start:from,end:to,vertical:$('format').value=='vertical',limit:+$('limit').value,volume:+$('volume').value/100,muted:t===-1,...settingsForExport(),track:Math.max(t,0)})
};
window.rift=(event,v)=>{
 if(event=='status')update(v);
 if(event=='apps'){sourceList=v;if(page=='mixer')drawMixer()}
 if(event=='games'){sources=v;if($('gameSelect').open)fillGames()}
 if(event=='toast'){
 if(welcome.open&&v.error){$('setupError').textContent=setupLang=='en'?window.enText(v.text):v.text;show('setupError',true);setupPending=false}
 else toast(v.text,v.error)
 }
 if(event==='clips'){
  // A refresh is asynchronous. Keep the existing cards, focus and decoder
  // when the index is unchanged.
  if(v.length===library.length&&v.every((c,i)=>{
   const old=library[i];return ['file','bytes','favorite','title','trashed','game','thumb','width','height','duration','fps','tracks'].every(k=>c[k]===old[k])&&c.labels.every((n,j)=>n===old.labels[j])
  }))return;
  library=v;draw()
 }
 if(event=='configured'){const m=page=='mixer';completeSetup(v);populate(v);if(!m)go('home')}
 if(event=='done'&&v.edit&&page=='edit'){filter='export';$('sort').value='recent';$('query').value='';$('byGame').value='';go('library')}
};
document.addEventListener('contextmenu',ev=>ev.preventDefault());
