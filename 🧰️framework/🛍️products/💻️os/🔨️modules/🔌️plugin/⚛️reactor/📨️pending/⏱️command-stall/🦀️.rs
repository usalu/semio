//! ⏱️ The idle streak of a retained command, counted by the turn that steps it.

/// 🛑️ The fault code a retained command carries when it stayed pending for [`command_idle_turn_limit`] consecutive turns that consumed no work and moved no retained stock; the shell names and localizes it (`⏱️command-stall`).
pub const COMMAND_STALLED_FAULT_CODE:&str="plugin.command-stalled";

/// ⏳️ The consecutive quiet turns a retained command may spend before the reactor faults it: a spinning guest answers `more-work` thousands of times per second, a host that is only waiting on a job paces its turns at 25 ms or more and never reaches the limit inside the shell's 300 s command wall.
pub const COMMAND_IDLE_TURN_LIMIT:u32=16_384;

thread_local!{
    static COMMAND_IDLE_STREAK:std::cell::Cell<(u32,u64,u32)>=const{std::cell::Cell::new((0,0,0))};
    static COMMAND_IDLE_LIMIT:std::cell::Cell<u32>=const{std::cell::Cell::new(COMMAND_IDLE_TURN_LIMIT)};
    static COMMAND_LAST_COST:std::cell::Cell<(u32,u64,[u64;5])>=const{std::cell::Cell::new((0,0,NO_COST))};
}

/// 🚫️ The cost witness of a turn that is no silent turn, so no later turn can repeat it.
const NO_COST:[u64;5]=[u64::MAX;5];

/// 🔇️ Whether one turn of the command `seq` of `instance` made no progress: it produced no frame, effect or event (`silent`) and either cost nothing or cost exactly what the previous silent turn of the same command cost (`cost` is the fuel and the four retained counters the turn spent), the fixed price of re-examining an unmoved state. A turn that moves the command changes what it costs, a turn that produces output is never quiet.
#[doc(hidden)]
pub fn command_turn_is_quiet(instance:u32,seq:u64,silent:bool,cost:[u64;5])->bool{COMMAND_LAST_COST.with(|slot|{let (i,s,last)=slot.get();let repeats=(i,s)==(instance,seq)&&last==cost;slot.set((instance,seq,if silent{cost}else{NO_COST}));silent&&(cost==[0;5]||repeats)})}

/// 🔢️ The idle limit this thread's reactor enforces; laws lower it through [`set_command_idle_turn_limit`].
pub fn command_idle_turn_limit()->u32{COMMAND_IDLE_LIMIT.with(|limit|limit.get())}

/// 🛑️ Whether a streak of consecutive quiet turns exhausts this thread's idle limit, so the reactor faults the command as stalled.
#[doc(hidden)]
pub fn command_stalled(streak:u32)->bool{streak>=command_idle_turn_limit()}

/// 🧪️ Lowers or restores the idle limit of this thread's reactor so a law can reach it without spinning for minutes.
#[doc(hidden)]
pub fn set_command_idle_turn_limit(limit:u32){COMMAND_IDLE_LIMIT.with(|slot|slot.set(limit))}

/// 📏️ Counts one turn of the command `seq` of `instance`: a quiet turn extends the streak, any other turn (or another command) restarts it; returns the streak.
#[doc(hidden)]
pub fn note_command_turn(instance:u32,seq:u64,quiet:bool)->u32{COMMAND_IDLE_STREAK.with(|slot|{let (i,s,n)=slot.get();let n=if (i,s)==(instance,seq){n}else{0};let n=if quiet{n.saturating_add(1)}else{0};slot.set((instance,seq,n));n})}

/// 🧾️ The cost ledger of one turn of a retained command: every step of the turn adds to it, the turn settles its idle streak once.
#[doc(hidden)]
#[derive(Default)]
pub struct CommandTurnLedger{silent:bool,cost:[u64;5],steps:u32}

impl CommandTurnLedger{
    /// 🆕️ An empty ledger of the turn that begins now.
    pub fn new()->Self{Self{silent:true,cost:[0;5],steps:0}}

    /// 👣️ Records one step (`silent`: no frame, effect or event; `cost`: fuel and the four retained counters it spent); returns whether the step paid, so the turn may step again while its slice is open.
    pub fn step(&mut self,silent:bool,cost:[u64;5])->bool{self.silent&=silent;self.steps=self.steps.saturating_add(1);for(total,paid)in self.cost.iter_mut().zip(cost){*total=total.saturating_add(paid)}cost!=[0;5]}

    /// 📏️ Settles the turn once: whether it was quiet and the idle streak of its command.
    pub fn settle(self,instance:u32,seq:u64)->(bool,u32){let quiet=self.steps>0&&command_turn_is_quiet(instance,seq,self.silent,self.cost);(quiet,note_command_turn(instance,seq,quiet))}
}

#[cfg(test)]
mod tests{
    use super::*;

    #[test]
    fn many_equal_cost_paid_steps_in_one_turn_never_stall(){
        set_command_idle_turn_limit(16);
        let mut turn=CommandTurnLedger::new();
        let mut continued=0;
        for _ in 0..64{if turn.step(true,[1,1,17,0,0]){continued+=1}}
        assert_eq!(continued,64,"every paid step lets the turn step again");
        let(quiet,streak)=turn.settle(900,1);
        assert!(!quiet&&!command_stalled(streak),"64 equal-cost steps of one turn are progress, not 64 idle turns");
    }

    #[test]
    fn a_decode_of_equal_cost_values_completes_across_turns_under_the_stall_limit(){
        set_command_idle_turn_limit(16);
        let mut remaining=4000_u32;
        let mut stalled=false;
        while remaining>0{
            let mut turn=CommandTurnLedger::new();
            for _ in 0..50{if remaining==0||!turn.step(true,[1,1,17,0,0]){break}remaining-=1}
            let(_,streak)=turn.settle(901,1);
            stalled|=command_stalled(streak);
        }
        assert!(!stalled,"a funded decode of equal values is progress every turn");
    }

    #[test]
    fn turns_without_paid_steps_still_stall(){
        set_command_idle_turn_limit(16);
        let mut last=0;
        for _ in 0..20{let mut turn=CommandTurnLedger::new();assert!(!turn.step(true,[0;5]));last=turn.settle(902,1).1}
        assert!(command_stalled(last),"unpaid turns still reach the limit");
    }
}
