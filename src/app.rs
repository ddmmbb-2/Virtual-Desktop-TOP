use crate::logic::{self, Gate, Rect, Dwell};
use std::{cell::RefCell, mem::{size_of,zeroed}, ptr::{null,null_mut}, os::windows::process::CommandExt, process::Command, time::{Duration,Instant}};
use windows_sys::Win32::{Foundation::*,Graphics::Gdi::*,System::{LibraryLoader::GetModuleHandleW,Threading::CreateMutexW},UI::{WindowsAndMessaging::*,Input::KeyboardAndMouse::*,Shell::*,HiDpi::*}};
const TRAY:u32=WM_APP+1;
const EDGE_CLICK:u32=WM_APP+2;
const DELAY_BASE:u16=200;
const DELAYS:[u64;12]=[0,500,1000,2000,3000,4000,5000,6000,7000,8000,9000,10000];
const OPEN:u16=101;const PAUSE:u16=102;const STARTUP:u16=103;const CORNERS:u16=104;const FULLSCREEN:u16=105;const EXIT:u16=106;
const RUN_KEY:&str=r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
fn w(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
unsafe fn msg(h:HWND,s:&str){MessageBoxW(h,w(s).as_ptr(),w("Virtual Desktop TOP").as_ptr(),MB_OK|MB_ICONINFORMATION);}
fn reg()->Command{let mut c=Command::new("reg.exe");c.creation_flags(0x08000000);c}
fn startup_enabled()->bool{reg().args(["query",RUN_KEY,"/v","DeskSpace"]).output().is_ok_and(|o|o.status.success())}
fn set_startup(enabled:bool)->Result<(),String>{let mut c=reg();if enabled{let exe=std::env::current_exe().map_err(|e|e.to_string())?;let arg=format!("\"{}\"",exe.display());c.args(["add",RUN_KEY,"/v","DeskSpace","/t","REG_SZ","/d",&arg,"/f"]);}else{if !startup_enabled(){return Ok(())}c.args(["delete",RUN_KEY,"/v","DeskSpace","/f"]);}let o=c.output().map_err(|e|e.to_string())?;if o.status.success(){Ok(())}else{Err("無法更新登入時自動啟動設定".into())}}
fn prefs_path()->std::path::PathBuf{std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_else(||".".into())).join("DeskSpace").join("hotedge.ini")}
fn load_prefs()->(bool,bool,u64){let s=std::fs::read_to_string(prefs_path()).unwrap_or_default();let delay=s.lines().find_map(|l|l.strip_prefix("delay_ms=").and_then(|v|v.parse::<u64>().ok())).filter(|v|DELAYS.contains(v)).unwrap_or(3000);(!s.lines().any(|l|l=="corners=0"),!s.lines().any(|l|l=="fullscreen=0"),delay)}
fn save_prefs(corners:bool,fullscreen:bool,delay_ms:u64)->std::io::Result<()>{let p=prefs_path();if let Some(parent)=p.parent(){std::fs::create_dir_all(parent)?;}std::fs::write(p,format!("corners={}\nfullscreen={}\ndelay_ms={}\n",corners as u8,fullscreen as u8,delay_ms))}
unsafe extern "system" fn monitor_cb(_:HMONITOR,_:HDC,r:*mut RECT,data:LPARAM)->BOOL{if !r.is_null(){let r=*r;(&mut *(data as *mut Vec<Rect>)).push(Rect{l:r.left,t:r.top,r:r.right,b:r.bottom});}1}
unsafe fn monitors()->Vec<Rect>{let mut v=Vec::new();EnumDisplayMonitors(null_mut(),null(),Some(monitor_cb),&mut v as *mut _ as LPARAM);v}
unsafe fn class(h:HWND)->String{let mut b=[0u16;128];let n=GetClassNameW(h,b.as_mut_ptr(),b.len() as i32);String::from_utf16_lossy(&b[..n.max(0) as usize])}
unsafe fn task_view_open()->bool{let h=GetForegroundWindow();if h.is_null(){return false}let root=GetAncestor(h,GA_ROOT);let c=class(if root.is_null(){h}else{root});c=="MultitaskingViewFrame"||c=="XamlExplorerHostIslandWindow"}
unsafe fn fullscreen(rects:&[Rect])->bool{let f=GetForegroundWindow();if f.is_null()||f==GetDesktopWindow()||f==GetShellWindow()||IsZoomed(f)!=0{return false}if ["Progman","WorkerW","Shell_TrayWnd","Shell_SecondaryTrayWnd"].contains(&class(f).as_str()){return false}let mut r:RECT=zeroed();if GetWindowRect(f,&mut r)==0{return false}rects.iter().any(|m|(r.left-m.l).abs()<=2&&(r.top-m.t).abs()<=2&&(r.right-m.r).abs()<=2&&(r.bottom-m.b).abs()<=2)}
unsafe fn input_busy()->bool{GetAsyncKeyState(VK_LBUTTON as i32)<0||other_input_busy()}
unsafe fn other_input_busy()->bool{[VK_RBUTTON,VK_MBUTTON,VK_XBUTTON1,VK_XBUTTON2,VK_SHIFT,VK_CONTROL,VK_MENU,VK_LWIN,VK_RWIN,VK_TAB].iter().any(|k|GetAsyncKeyState(*k as i32)<0)}
unsafe fn open_task_view()->bool{
    // One batch preserves order; never manually manipulate virtual desktops.
    let keys=[(VK_LWIN,0),(VK_TAB,0),(VK_TAB,KEYEVENTF_KEYUP),(VK_LWIN,KEYEVENTF_KEYUP)];
    let mut inputs:[INPUT;4]=zeroed();
    for (i,(key,flags)) in keys.into_iter().enumerate(){inputs[i].r#type=INPUT_KEYBOARD;inputs[i].Anonymous.ki=KEYBDINPUT{wVk:key,wScan:0,dwFlags:flags,time:0,dwExtraInfo:0};}
    let sent=SendInput(inputs.len() as u32,inputs.as_ptr(),size_of::<INPUT>() as i32);
    if sent>0&&sent<4{let mut releases:[INPUT;2]=zeroed();for (i,key) in [VK_TAB,VK_LWIN].into_iter().enumerate(){releases[i].r#type=INPUT_KEYBOARD;releases[i].Anonymous.ki=KEYBDINPUT{wVk:key,wScan:0,dwFlags:KEYEVENTF_KEYUP,time:0,dwExtraInfo:0};}SendInput(2,releases.as_ptr(),size_of::<INPUT>() as i32);}
    sent==4
}
// Resource ID 1 is the icon embedded by build.rs. LoadIconW returns a shared handle.
unsafe fn app_icon()->HICON {
    let icon=LoadIconW(GetModuleHandleW(null()),1usize as *const u16);
    if icon.is_null(){LoadIconW(null_mut(),IDI_APPLICATION)}else{icon}
}
unsafe fn tray(h:HWND,paused:bool)->NOTIFYICONDATAW{let mut n:NOTIFYICONDATAW=zeroed();n.cbSize=size_of::<NOTIFYICONDATAW>() as u32;n.hWnd=h;n.uID=1;n.uFlags=NIF_MESSAGE|NIF_ICON|NIF_TIP;n.uCallbackMessage=TRAY;n.hIcon=app_icon();let tip=w(if paused{"Virtual Desktop TOP - 已暫停"}else{"Virtual Desktop TOP - 上緣點擊或停留開啟工作檢視"});n.szTip[..tip.len()].copy_from_slice(&tip);n}
thread_local!{static EDGE_OWNER:std::cell::Cell<HWND>=const{std::cell::Cell::new(null_mut())};static EDGE_PRESSED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
unsafe extern "system" fn edge_proc(h:HWND,m:u32,wp:WPARAM,lp:LPARAM)->LRESULT{match m{WM_MOUSEACTIVATE=>return MA_NOACTIVATE as isize,WM_ERASEBKGND=>return 1,WM_SETTEXT=>{let r=DefWindowProcW(h,m,wp,lp);InvalidateRect(h,null(),0);return r},WM_PAINT=>{let mut ps:PAINTSTRUCT=zeroed();let dc=BeginPaint(h,&mut ps);let mut r:RECT=zeroed();GetClientRect(h,&mut r);let b=CreateSolidBrush(0x00BD7432);FillRect(dc,&r,b);DeleteObject(b as HGDIOBJ);SetBkMode(dc,TRANSPARENT as i32);SetTextColor(dc,0x00FFFFFF);SelectObject(dc,GetStockObject(DEFAULT_GUI_FONT));let mut buf=[0u16;128];GetWindowTextW(h,buf.as_mut_ptr(),128);DrawTextW(dc,buf.as_ptr(),-1,&mut r,DT_CENTER|DT_VCENTER|DT_SINGLELINE|DT_NOPREFIX);EndPaint(h,&ps);return 0},WM_LBUTTONDOWN=>{EDGE_PRESSED.with(|v|v.set(true));return 0},WM_SHOWWINDOW=>{if wp==0{EDGE_PRESSED.with(|v|v.set(false));}},WM_LBUTTONUP=>{if EDGE_PRESSED.with(|v|v.replace(false)){EDGE_OWNER.with(|o|{let owner=o.get();if !owner.is_null(){PostMessageW(owner,EDGE_CLICK,0,0);}});}return 0},_=>{}}DefWindowProcW(h,m,wp,lp)}
fn delay_label(ms:u64)->String{if ms==0{"僅點擊（不自動開啟）".into()}else if ms==500{"0.5 秒".into()}else{format!("{} 秒",ms/1000)}}
unsafe fn create_edge_window(inst:HINSTANCE)->HWND{let cls=w("DeskSpaceEdgeButton");let wc=WNDCLASSW{style:0,lpfnWndProc:Some(edge_proc),cbClsExtra:0,cbWndExtra:0,hInstance:inst,hIcon:null_mut(),hCursor:LoadCursorW(null_mut(),IDC_HAND),hbrBackground:null_mut(),lpszMenuName:null(),lpszClassName:cls.as_ptr()};if RegisterClassW(&wc)==0{return null_mut()}CreateWindowExW(WS_EX_TOOLWINDOW|WS_EX_TOPMOST|WS_EX_NOACTIVATE,cls.as_ptr(),w("").as_ptr(),WS_POPUP,0,0,220,38,null_mut(),null_mut(),inst,null())}
struct State{edge_h:HWND,edge_rect:Option<Rect>,dwell:Option<Dwell>,delay_ms:u64,last_label:String,h:HWND,gate:Gate,paused:bool,corners:bool,skip_fullscreen:bool,startup:bool,rects:Vec<Rect>,last_mon:Instant,last_fire:Option<Instant>,taskbar:u32}
thread_local!{static STATE:RefCell<Option<State>>=const{RefCell::new(None)};}
impl State{
    unsafe fn hide_edge(&mut self){if self.edge_rect.take().is_some(){ShowWindow(self.edge_h,SW_HIDE);}self.dwell=None;self.last_label.clear();EDGE_PRESSED.with(|v|v.set(false));}
    unsafe fn cancel(&mut self){self.hide_edge();self.gate.reset();}
    unsafe fn blocked(&self,now:Instant)->bool{self.paused||other_input_busy()||task_view_open()||(self.skip_fullscreen&&fullscreen(&self.rects))||self.last_fire.is_some_and(|t|now.duration_since(t)<Duration::from_millis(900))}
    unsafe fn fire(&mut self,now:Instant){self.cancel();self.last_fire=Some(now);open_task_view();}
    unsafe fn click(&mut self){let now=Instant::now();let mut p:POINT=zeroed();if GetCursorPos(&mut p)!=0&&self.edge_rect.is_some_and(|r|r.contains(p.x,p.y))&&!self.blocked(now)&&!input_busy(){self.fire(now);}}
    unsafe fn tick(&mut self){
        let now=Instant::now();
        if now.duration_since(self.last_mon)>=Duration::from_secs(2){self.rects=monitors();self.last_mon=now;}
        let mut p:POINT=zeroed();if GetCursorPos(&mut p)==0{self.cancel();return}
        let left=GetAsyncKeyState(VK_LBUTTON as i32)<0;
        let edge=logic::top_edge(&self.rects,p.x,p.y,self.corners);
        let rearm=logic::rearm_zone(&self.rects,p.x,p.y);
        let inside=self.edge_rect.is_some_and(|r|r.contains(p.x,p.y));
        if self.blocked(now)||(left&&!(inside&&EDGE_PRESSED.with(|v|v.get()))){self.cancel();return}
        let excluded_top=!edge&&self.rects.iter().any(|m|m.contains(p.x,p.y)&&p.y==m.t);
        if self.edge_rect.is_some()&&!edge&&(!inside||excluded_top){self.hide_edge();self.gate.update(false,true,false);return}
        if self.edge_rect.is_none()&&!self.gate.update(edge,rearm,false){return}
        if edge&&!left{if let Some(m)=self.rects.iter().find(|m|m.contains(p.x,p.y)){
            let width=220.min(m.r-m.l);let height=38.min(m.b-m.t);
            let x=(p.x-width/2).clamp(m.l,m.r-width);let r=Rect{l:x,t:m.t,r:x+width,b:m.t+height};
            if self.edge_rect.map(|v|(v.l,v.t,v.r,v.b))!=Some((r.l,r.t,r.r,r.b)){
                if SetWindowPos(self.edge_h,HWND_TOPMOST,r.l,r.t,width,height,SWP_NOACTIVATE|SWP_SHOWWINDOW)==0{self.cancel();return}
                self.edge_rect=Some(r);
            }
        }}
        if self.edge_rect.is_none(){return}
        let dwell=self.dwell.get_or_insert_with(||Dwell::new(p.x,p.y,now));
        let elapsed=dwell.update(p.x,p.y,now,left);
        if !left&&self.delay_ms!=0&&elapsed>=self.delay_ms{self.fire(now);return}
        let label=if self.delay_ms==0{"工作檢視 ↑  點擊開啟".to_string()}else{let remaining=self.delay_ms.saturating_sub(elapsed);format!("工作檢視 ↑  {:.1} 秒",((remaining+99)/100) as f64/10.0)};
        if label!=self.last_label{SetWindowTextW(self.edge_h,w(&label).as_ptr());self.last_label=label;}
    }
    unsafe fn menu(&mut self)->u16{self.cancel();let m=CreatePopupMenu();if m.is_null(){return 0}AppendMenuW(m,MF_STRING,OPEN as usize,w("開啟 Windows 工作檢視").as_ptr());AppendMenuW(m,MF_STRING,PAUSE as usize,w(if self.paused{"恢復上方邊界觸發"}else{"暫停上方邊界觸發"}).as_ptr());AppendMenuW(m,MF_SEPARATOR,0,null());let sub=CreatePopupMenu();if !sub.is_null(){for (i,ms) in DELAYS.iter().enumerate(){AppendMenuW(sub,MF_STRING|if *ms==self.delay_ms{MF_CHECKED}else{MF_UNCHECKED},(DELAY_BASE+i as u16) as usize,w(&delay_label(*ms)).as_ptr());}if AppendMenuW(m,MF_POPUP,sub as usize,w(&format!("等待時間：{}",delay_label(self.delay_ms))).as_ptr())==0{DestroyMenu(sub);}}for (id,checked,label) in [(STARTUP,self.startup,"登入 Windows 時自動啟動"),(CORNERS,self.corners,"排除上方兩個角落"),(FULLSCREEN,self.skip_fullscreen,"全螢幕程式暫停觸發")]{AppendMenuW(m,MF_STRING|if checked{MF_CHECKED}else{MF_UNCHECKED},id as usize,w(label).as_ptr());}AppendMenuW(m,MF_SEPARATOR,0,null());AppendMenuW(m,MF_STRING,EXIT as usize,w("結束 Virtual Desktop TOP").as_ptr());let mut p:POINT=zeroed();GetCursorPos(&mut p);SetForegroundWindow(self.h);let id=TrackPopupMenu(m,TPM_RETURNCMD|TPM_NONOTIFY|TPM_RIGHTBUTTON,p.x,p.y,0,self.h,null());PostMessageW(self.h,WM_NULL,0,0);DestroyMenu(m);id as u16}
    unsafe fn action(&mut self,id:u16)->bool{if let Some(ms)=id.checked_sub(DELAY_BASE).and_then(|i|DELAYS.get(i as usize)).copied(){match save_prefs(self.corners,self.skip_fullscreen,ms){Ok(())=>{self.delay_ms=ms;self.cancel();},Err(e)=>msg(self.h,&format!("無法儲存設定：{e}"))}return false}match id{OPEN=>{self.cancel();self.last_fire=Some(Instant::now());if !task_view_open()&&!input_busy()&&!open_task_view(){msg(self.h,"Windows 未接受 Win+Tab 輸入。");}},PAUSE=>{self.paused=!self.paused;self.cancel();Shell_NotifyIconW(NIM_MODIFY,&tray(self.h,self.paused));},STARTUP=>{match set_startup(!self.startup){Ok(())=>self.startup=!self.startup,Err(e)=>msg(self.h,&e)}},CORNERS|FULLSCREEN=>{let (a,b)=if id==CORNERS{(!self.corners,self.skip_fullscreen)}else{(self.corners,!self.skip_fullscreen)};match save_prefs(a,b,self.delay_ms){Ok(())=>{self.corners=a;self.skip_fullscreen=b;self.cancel();},Err(e)=>msg(self.h,&format!("無法儲存設定：{e}"))}},EXIT=>return true,_=>{}}false}
}
unsafe extern "system" fn proc(h:HWND,m:u32,wp:WPARAM,lp:LPARAM)->LRESULT{let mut handled=false;let mut quit=false;STATE.with(|cell|{if let Ok(mut opt)=cell.try_borrow_mut(){if let Some(s)=opt.as_mut(){if m==s.taskbar&&m!=0{Shell_NotifyIconW(NIM_ADD,&tray(h,s.paused));handled=true;return}match m{WM_TIMER=>{s.tick();handled=true},WM_DISPLAYCHANGE=>{s.rects=monitors();s.cancel();handled=true},EDGE_CLICK=>{s.click();handled=true},TRAY=>{if lp as u32==WM_RBUTTONUP{let id=s.menu();quit=s.action(id);}else if lp as u32==WM_LBUTTONDBLCLK{quit=s.action(OPEN);}handled=true},WM_CLOSE=>{quit=true;handled=true},_=>{}}}}});if quit{DestroyWindow(h);return 0}if m==WM_DESTROY{STATE.with(|c|{if let Ok(mut o)=c.try_borrow_mut(){if let Some(s)=o.take(){DestroyWindow(s.edge_h);}}});KillTimer(h,1);Shell_NotifyIconW(NIM_DELETE,&tray(h,false));PostQuitMessage(0);return 0}if handled{0}else{DefWindowProcW(h,m,wp,lp)}}
pub fn run(){unsafe{let mutex=CreateMutexW(null(),0,w("Local\\DeskSpace-0.1").as_ptr());if mutex.is_null(){msg(null_mut(),"無法建立單一執行個體鎖。");return}if GetLastError()==ERROR_ALREADY_EXISTS{msg(null_mut(),"Virtual Desktop TOP（或舊版 DeskSpace）已在執行，請先結束舊版。");CloseHandle(mutex);return}let _=SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);let cls=w("DeskSpaceHotEdge");let inst=GetModuleHandleW(null());let wc=WNDCLASSW{style:0,lpfnWndProc:Some(proc),cbClsExtra:0,cbWndExtra:0,hInstance:inst,hIcon:app_icon(),hCursor:LoadCursorW(null_mut(),IDC_ARROW),hbrBackground:null_mut(),lpszMenuName:null(),lpszClassName:cls.as_ptr()};if RegisterClassW(&wc)==0{msg(null_mut(),"無法註冊視窗類別。");CloseHandle(mutex);return}let h=CreateWindowExW(WS_EX_TOOLWINDOW,cls.as_ptr(),w("Virtual Desktop TOP v0.3.3").as_ptr(),WS_POPUP,0,0,0,0,null_mut(),null_mut(),inst,null());if h.is_null(){msg(null_mut(),"無法建立背景視窗。");CloseHandle(mutex);return}let edge_h=create_edge_window(inst);if edge_h.is_null(){msg(h,"無法建立上緣按鈕。");DestroyWindow(h);CloseHandle(mutex);return}EDGE_OWNER.with(|v|v.set(h));let (corners,skip_fullscreen,delay_ms)=load_prefs();let startup=startup_enabled();let s=State{h,edge_h,edge_rect:None,dwell:None,delay_ms,last_label:String::new(),gate:Gate::default(),paused:false,corners,skip_fullscreen,startup,rects:monitors(),last_mon:Instant::now(),last_fire:None,taskbar:RegisterWindowMessageW(w("TaskbarCreated").as_ptr())};STATE.with(|c|*c.borrow_mut()=Some(s));if Shell_NotifyIconW(NIM_ADD,&tray(h,false))==0{msg(h,"無法建立系統匣圖示，程式將結束。");DestroyWindow(h);CloseHandle(mutex);return}if SetTimer(h,1,25,None)==0{msg(h,"無法啟動邊界偵測。");DestroyWindow(h);CloseHandle(mutex);return}let mut m:MSG=zeroed();while GetMessageW(&mut m,null_mut(),0,0)>0{TranslateMessage(&m);DispatchMessageW(&m);}CloseHandle(mutex);}}
