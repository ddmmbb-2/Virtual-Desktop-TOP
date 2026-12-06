#[derive(Clone, Copy, Debug)]
pub struct Rect {pub l:i32,pub t:i32,pub r:i32,pub b:i32}
impl Rect {pub fn contains(self,x:i32,y:i32)->bool{x>=self.l&&x<self.r&&y>=self.t&&y<self.b}}
// Only exposed upper edges count; stacked physical displays must remain traversable.
// The 20px corner exclusion avoids the close button on maximized windows.
pub fn top_edge(rects:&[Rect],x:i32,y:i32,corners:bool)->bool {
    rects.iter().any(|m| m.contains(x,y)&&y==m.t&&(!corners||(x-m.l>=20&&m.r-1-x>=20))&&!rects.iter().any(|other|other.contains(x,y.saturating_sub(1))))
}
pub fn rearm_zone(rects:&[Rect],x:i32,y:i32)->bool {
    rects.iter().any(|m|m.contains(x,y)&&y-m.t>=32)
}
#[derive(Default)]
pub struct Gate { armed:bool }
impl Gate {
    pub fn reset(&mut self){self.armed=false;}
    // 'blocked' also disarms at the edge, so releasing a drag or leaving Task View
    // does not cause an unexpected hotkey while the pointer remains there.
    pub fn update(&mut self,edge:bool,rearm:bool,blocked:bool)->bool {
        if blocked {self.armed=false;return false;}
        if rearm {self.armed=true;}
        if edge && self.armed {self.armed=false;return true;}
        false
    }
}
#[cfg(test)]mod tests {
    use super::*;
    const R:Rect=Rect{l:0,t:0,r:1920,b:1080};
    #[test]fn one_activation_per_entry(){let mut g=Gate::default();assert!(!g.update(true,false,false));assert!(!g.update(false,true,false));assert!(g.update(true,false,false));assert!(!g.update(true,false,false));assert!(!g.update(false,false,false));assert!(!g.update(true,false,false));g.update(false,true,false);assert!(g.update(true,false,false));}
    #[test]fn blocked_requires_rearm(){let mut g=Gate::default();g.update(false,true,false);assert!(!g.update(true,false,true));assert!(!g.update(true,false,false));g.update(false,true,false);assert!(g.update(true,false,false));}
    #[test]fn edges_and_corners(){assert!(top_edge(&[R],500,0,true));assert!(!top_edge(&[R],500,1,true));assert!(!top_edge(&[R],1919,0,true));assert!(top_edge(&[R],1919,0,false));assert!(!rearm_zone(&[R],500,31));assert!(rearm_zone(&[R],500,32));}
    #[test]fn stacked_and_negative(){let upper=Rect{l:-100,t:-900,r:900,b:0};assert!(!top_edge(&[R,upper],500,0,true));assert!(top_edge(&[R,upper],1000,0,true));assert!(top_edge(&[R,upper],500,-900,true));}
}

use std::time::Instant;
// Small pointer jitter is allowed; movement or a held button resets the countdown.
pub struct Dwell {x:i32,y:i32,since:Instant}
impl Dwell {
    pub fn new(x:i32,y:i32,now:Instant)->Self{Self{x,y,since:now}}
    pub fn update(&mut self,x:i32,y:i32,now:Instant,pressed:bool)->u64{
        if pressed||self.x.abs_diff(x)>3||self.y.abs_diff(y)>3{*self=Self::new(x,y,now);}
        now.saturating_duration_since(self.since).as_millis() as u64
    }
}
#[cfg(test)]mod dwell_tests{
    use super::*;use std::time::Duration;
    #[test]fn stationary_and_jitter(){let t=Instant::now();let mut d=Dwell::new(100,0,t);assert_eq!(d.update(102,1,t+Duration::from_secs(3),false),3000);}
    #[test]fn motion_and_press_restart(){let t=Instant::now();let mut d=Dwell::new(100,0,t);assert_eq!(d.update(104,0,t+Duration::from_secs(2),false),0);assert_eq!(d.update(104,0,t+Duration::from_secs(3),false),1000);assert_eq!(d.update(104,0,t+Duration::from_secs(4),true),0);}
}
