//! 🎫️ Orders and evaluates the machine admission queue.
use super::{charge::{self, Charge}, conflict, floor, fraction, hard, observation, observed, protocol, reserved, EvaluationContext, Field, Number};
use serde_json::{json, Value};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

#[derive(Clone,Copy)]
struct Waiter<'a> {
    row:&'a Value,
    request:&'a Value,
    priority:&'a str,
    id:&'a str,
    arrived:Number,
    growth:bool,
    measured:bool,
    aged:bool,
}

impl<'a> Waiter<'a>{
    fn session(self)->Option<&'a str>{self.row.named("session")}
    fn queued(self)->Number{self.request.optional("queuedSinceMs").unwrap_or(self.arrived)}
    fn min_jobs(self)->i64{self.request.number("minimumJobs") as i64}
    fn preferred(self)->i64{self.request.number("preferredJobs") as i64}
    fn need(self,jobs:i64)->Number{self.request.number("fixedMegabytes")+jobs as Number*self.request.number("perJobMegabytes")}
    fn cpu(self,jobs:i64)->Number{jobs as Number*self.request.number("cpuPerJob")}
    fn fresh(self)->bool{!self.row.yes("upgrade")&&!self.row.yes("grow")&&!self.request.yes("elastic")}
    fn occupied_by_other(self,occupied:&HashMap<&str,&str>)->bool{
        self.request.named("exclusiveKey").and_then(|key|occupied.get(key)).is_some_and(|id|*id!=self.id)
    }
    fn headable(self,allow_growth:bool)->bool{class_flag(self.priority,"headsLine")&&!self.request.yes("quiet")&&self.fresh()&&!self.row.has("rebuild")&&(!self.growth||allow_growth)}
    fn interactive(self)->bool{self.priority=="interactive"&&!self.aged}
    /// 🧎️ Whether the head yields its reservation: unreachable for at least `wait.unreachableYieldMilliseconds` (`unreachableSinceMs` of the waiter file), like `hostHeadYieldsV1`.
    fn yields(self,wait:&Value,now:Number)->bool{self.row.optional("unreachableSinceMs").zip(wait.optional("unreachableYieldMilliseconds")).is_some_and(|(since,bound)|now-since>=bound)}
}

#[derive(Clone,Copy)]
struct Grant<'a>{row:&'a Value,held:Number,unrealized:Number,committed:Number,fair_committed:Number}

/// 🫥️ The classes a waiting request of `priority` holds back (`Protocol.classes` of the schema); a class the table does not name holds nothing back.
fn class_holds_back(priority:&str)->Vec<&'static str>{protocol()["classes"][priority]["holdsBack"].as_array().into_iter().flatten().filter_map(Value::as_str).collect()}

/// 🫥️ One flag of the class table (`raisesBarrier`, `headsLine`); absent is false.
fn class_flag(priority:&str,name:&str)->bool{protocol()["classes"][priority][name].as_bool().unwrap_or(false)}

fn service(waiter:Waiter<'_>)->bool{waiter.request.text("operation")=="interactive-service"&&waiter.request.text("priority")=="interactive"}

fn light(waiter:Waiter<'_>)->bool{waiter.request.yes("light")&&!service(waiter)}

fn rank(waiter:Waiter<'_>)->Number{
    if service(waiter){return protocol()["priorityOrder"].optional("top").unwrap_or(1.)-1.;}
    let reduced=if waiter.row.yes("grow")&&!waiter.request.yes("retainReservation")||waiter.request.yes("elastic"){2.}else{0.};
    let order=&protocol()["priorityOrder"];
    reduced+order.optional(waiter.priority).unwrap_or_else(||order.as_object().into_iter().flat_map(|rows|rows.values()).filter_map(Value::as_f64).fold(0.,Number::max)+1.)-1.
}

fn order<'a>(waiters:&'a [Value], ledger:&[Value], active:&[Grant<'_>], now:Number, aging:Number, growth_first:bool)->Vec<Waiter<'a>>{
    let mut held=HashMap::new();
    for grant in active{
        if let Some(session)=grant.row.named("session"){*held.entry(session).or_insert(0.)+=grant.fair_committed;}
    }
    let ids:HashMap<_,_>=ledger.iter().map(|grant|(grant.text("id"),grant)).collect();
    let mut promoted=HashSet::new();
    let list:Vec<_>=waiters.iter().map(|row|{
        let request=&row["request"];
        let id=request.text("id");
        let arrived=row.number("arrivedAtMs");
        let priority=request.text("priority");
        let promoted=priority=="batch"&&now-arrived>=aging&&promoted.insert(id);
        let growth=request.text("label").strip_prefix("unit-growth:").is_some_and(|id|ids.get(id).is_some_and(|grant|!grant.has("lentSinceMs")));
        let measured=(row.yes("upgrade")||row.yes("grow"))&&request.text("operation")=="graph-plan"
            &&ledger.iter().any(|grant|grant.text("id")==id&&grant.text("operation")=="graph-plan"&&observed(grant)>0.);
        Waiter{row,request,id,priority:if promoted{"interactive"}else{priority},growth,measured,arrived,aged:promoted}
    }).filter(|waiter|!waiter.row.has("rebuild")||waiter.row.yes("upgrade")&&ids.get(waiter.id).is_some_and(|grant|grant["rebuildScope"]==waiter.row["rebuild"])).collect();
    let quiet_rank=list.iter().copied().filter(|waiter|waiter.request.yes("quiet")&&!waiter.row.yes("upgrade")&&!waiter.row.yes("grow")).map(rank).fold(Number::INFINITY,Number::min);
    let mut own:HashMap<u64,(Number,Number)>=HashMap::new();
    for waiter in list.iter().copied().filter(|waiter|waiter.fresh()){
        let key=waiter.row.number("pid") as u64;
        let found=own.entry(key).or_insert((Number::INFINITY,Number::INFINITY));
        *found=(found.0.min(rank(waiter)),found.1.min(waiter.arrived));
    }
    let mut list:Vec<_>=list.into_iter().map(|waiter|{
        let own_rank=rank(waiter).min(if waiter.measured{quiet_rank}else{Number::INFINITY});
        let adjusted=if waiter.row.yes("grow")&&waiter.request.yes("retainReservation"){
            own.get(&(waiter.row.number("pid") as u64)).map_or((own_rank,waiter.queued().min(waiter.arrived)),|(ranked,arrived)|{
                (own_rank.min(*ranked),waiter.queued().min(waiter.arrived).min(*arrived)-1.)
            })
        }else{(own_rank,waiter.arrived)};
        (waiter,adjusted)
    }).collect();
    list.sort_by(|(left,a),(right,b)|{
        let hungry=now-left.arrived>=aging;
        let other=now-right.arrived>=aging;
        let weighted=|a:Waiter<'_>,b:Waiter<'_>|held.get(a.session().unwrap_or_default()).copied().unwrap_or(0.)*b.row.optional("weight").unwrap_or(1.);
        (if growth_first{right.growth.cmp(&left.growth)}else{std::cmp::Ordering::Equal}).then(a.0.total_cmp(&b.0)).then(right.measured.cmp(&left.measured)).then(other.cmp(&hungry))
            .then_with(||if hungry{std::cmp::Ordering::Equal}else{weighted(*left,*right).total_cmp(&weighted(*right,*left))})
            .then(a.1.total_cmp(&b.1)).then_with(||left.id.encode_utf16().cmp(right.id.encode_utf16()))
    });
    list.into_iter().map(|(row,_)|row).collect()
}

#[derive(Default)]
struct State<'a>{
    room_observed:Number, room_budget:Number, unmanaged:Number, load:Number, own:Number,
    active_rampers:i64,quiet_left:i64,soft_left:i64,
    admitted:usize, waits:bool, blocked:bool,reserved:bool,plan_barrier:bool,plan_growth_waits:bool,
    held_needs:HashMap<&'a str,Number>,lent_taken:Number,heavy_taken:bool,emergency_owners:HashSet<&'a str>,
    decisions:Vec<Value>, heads:Vec<usize>,sessions:HashSet<&'a str>, occupied:HashMap<&'a str,&'a str>,
    barrier:Option<Barrier>, managed_trees:HashMap<observation::Tree<'a>,Number>,
    easy_margin:Option<Number>, now:Number, pending:Vec<(Number,Number)>,
}
impl State<'_> {
    fn emergency_available(&self, id: &str) -> bool {
        self.emergency_owners.is_empty() || self.emergency_owners.len() == 1 && self.emergency_owners.contains(id)
    }
}

#[derive(Clone,Copy)]
enum Head{Strict,Need{need:Number,waited:Number}}
#[derive(Clone,Copy)]
struct Barrier{extra:Number,soft:bool,interactive:bool,aged:bool,head:Head}

#[derive(Clone,Copy)]
struct Budget{
    floor:Number, cap:Number, observed:Number, budget:Number, ceiling:Number, drain:Number, idle_drain:Number, load:Number,
    unmanaged:Number, unrealized:Number, reserve:Number,
}

#[derive(Clone,Copy)]
struct Turn<'a>{
    waiter:Waiter<'a>, booked:Option<Grant<'a>>, observed:Number,budget:Number,install_observed:Number,install_budget:Number,load:Number,rampers:i64,
    held:Number,credit:Number,slack:Number,cap:Number,limit:Number, drained:Number, idle_drained:Number,yielding:bool, least:Number,essential:bool,hard:Option<&'static str>,
    quiet:bool,grows:bool,elastic:bool,backfilling:bool,growth:bool,leads:bool, resumed:Option<(observation::Tree<'a>,Number)>,
    at:usize,rebuild:bool,heavy:bool,heavy_blocked:bool,
}

impl Turn<'_>{
    fn need(self,jobs:i64)->Number{self.waiter.need(jobs).min(self.cap)}
    fn observed_cost(self,jobs:i64)->Number{(self.need(jobs)-self.held).max(0.)}
    fn budget_cost(self,jobs:i64)->Number{self.need(jobs).max(self.held)}
    fn fits(self,jobs:i64)->bool{
        self.observed_cost(jobs)<=self.observed&&(self.growth||self.budget_cost(jobs)<=self.budget)
            ||self.booked.is_some_and(|grant|self.observed_cost(jobs)<=grant.unrealized&&self.budget_cost(jobs)<=grant.committed)
    }
    fn booked_cpu(self)->Number{self.booked.map_or(0.,|grant|grant.row.number("cpu"))}
}

fn admit<'a>(state:&mut State<'a>,turn:Turn<'a>,jobs:i64,reason:&str,megabytes:Number,max_bypasses:usize){
    let waiter=turn.waiter;
    if turn.heavy_blocked{
        wait_for_capacity(state,turn,"queue-order");
        return;
    }
    if turn.heavy&&(jobs<waiter.preferred()||megabytes<waiter.need(waiter.preferred())){
        wait_for_capacity(state,turn,"memory");
        return;
    }
    if let Some(key)=waiter.request.named("exclusiveKey"){state.occupied.insert(key,waiter.id); }
    if waiter.priority=="lent"{state.lent_taken+=megabytes;}
    if turn.heavy{state.heavy_taken=true;}
    if reason=="override"{state.emergency_owners.insert(waiter.id);}
    if let Some(barrier)=&mut state.barrier{barrier.extra-=megabytes;}
    state.room_observed=turn.observed-turn.install_observed-(megabytes-turn.held).max(0.);
    state.room_budget=turn.budget-turn.slack-turn.install_budget-megabytes.max(turn.held);
    state.unmanaged-=turn.credit;
    if let Some((tree,held))=turn.resumed {
        let peak=state.managed_trees.entry(tree).or_insert(0.);
        *peak=Number::max(*peak,held);
    }
    if state.load.is_finite(){state.load=(if waiter.request.yes("install"){state.load}else{turn.load})-waiter.cpu(jobs);}
    state.own+=waiter.cpu(jobs)-turn.booked_cpu();
    state.admitted+=1;
    if let Some(margin)=state.easy_margin{if let Some(expected)=waiter.request.optional("expectedMilliseconds"){state.pending.push((stretched_end(margin,state.now,expected),megabytes));}}
    if let Some(session)=waiter.session(){state.sessions.insert(session);}
    state.active_rampers=turn.rampers+i64::from(waiter.request.yes("rampSlot"));
    if turn.quiet{state.quiet_left-=1;state.soft_left-=1;}
    else if !turn.backfilling{
        for head in &mut state.heads{*head+=1;if *head>=max_bypasses{state.blocked=true;}}
    }
    let rule=if reason=="override"{"essential"}else if turn.grows{"grow"}else if waiter.priority=="lent"{if turn.backfilling{"lent-backfill"}else{"lent"}}
        else if turn.backfilling{"backfill"}else if turn.rebuild{"rebuild"}else{"room"};
    let spare=state.room_observed.min(state.room_budget).floor();
    state.decisions.push(json!({"id":waiter.id,"verdict":"admit","jobs":jobs,"reservedMegabytes":megabytes,"reason":reason,"trace":{"rule":rule,"spareMegabytes":spare,"ahead":turn.at}}));
}

fn refuse<'a>(state:&mut State<'a>,turn:Turn<'a>,reason:&str,max_bypasses:usize){
    if turn.essential&&turn.hard.is_none()&&state.emergency_available(turn.waiter.id){
        let jobs=turn.waiter.min_jobs();
        admit(state,turn,jobs,"override",turn.need(jobs),max_bypasses);
        return;
    }
    wait_for_capacity(state,turn,reason);
}

fn wait_for_capacity<'a>(state:&mut State<'a>,turn:Turn<'a>,reason:&str){
    if turn.least<=turn.limit&&(turn.least<=turn.drained||!turn.yielding){for held in class_holds_back(turn.waiter.priority){let need=turn.least.min(turn.cap);let kept=state.held_needs.entry(held).or_insert(need);if turn.leads{*kept=kept.max(need);}}}
    if !turn.grows&&!turn.elastic&&class_flag(turn.waiter.priority,"raisesBarrier"){state.waits=true;}
    state.decisions.push(json!({"id":turn.waiter.id,"verdict":"wait","jobs":0,"reservedMegabytes":0,"reason":reason}));
}

/// 🗿️ The memory that grants of persistent operations (`wait.persistentOperations`, a resident service) hold: they never release, so a head of the line cannot count it as reachable. Mirrors `hostPersistentMegabytesV1`.
/// @see ../🧪️tests/🗿️persistent-holder/🦀️.rs
fn persistent_megabytes(wait:&Value,ledger:&[Value])->Number{
    let names:Vec<&str>=wait["persistentOperations"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    ledger.iter().filter(|grant|!grant.has("lentSinceMs")&&names.contains(&grant.text("operation")))
        .map(|grant|grant.optional("observedMegabytes").unwrap_or_else(||grant.number("reservedMegabytes"))).sum()
}

fn memory_scope(policy:&Value,host:&Value)->(Number,Number,Number,Number){
    let memory=&policy["memory"];
    let total=host.number("totalMegabytes");
    let floor=floor(policy,total);
    let cap=(total-floor).max(0.);
    let reserve=memory.optional("interactiveReserveBasisPoints").map_or(0.,|basis|total.min(fraction(total,basis).floor()
        .min(memory.optional("interactiveReserveMaximumMegabytes").unwrap_or(total)).max(memory.number("interactiveReserveMinimumMegabytes"))));
    let unmanaged=host.number("unmanagedMegabytes").max(reserve);
    (floor,cap,reserve,unmanaged)
}

fn memory_budget<'a>(policy:&Value,host:&Value,ledger:&'a [Value],now:Number)->(Budget,Vec<Grant<'a>>){
    let memory=&policy["memory"];
    let total=host.number("totalMegabytes");
    let (floor,cap,reserve,unmanaged)=memory_scope(policy,host);
    let share=(cap-unmanaged).max(0.);
    let charge=Charge{memory,share,now};
    let running=||ledger.iter().filter(|grant|!grant.has("lentSinceMs"));
    let credits=observation::credits(running(),|row|charge.reservation(row));
    let active:Vec<_>=running().map(|row|{
        let held=credits.get(row.text("id")).copied().or_else(||row.optional("observedMegabytes"));
        Grant{row,held:held.unwrap_or(0.),unrealized:charge.unrealized(row,held.unwrap_or(0.)),
            committed:charge.committed_with(row,held),fair_committed:charge.committed(row)}
    }).collect();
    let unrealized=active.iter().map(|grant|grant.unrealized).sum::<Number>();
    let observed_room=host.number("availableMegabytes")-floor-unrealized;
    let budget_cap=fraction(share,memory.number("budgetBasisPoints")).floor();
    let budget=budget_cap-active.iter().map(|grant|grant.committed).sum::<Number>();
    let persistent=persistent_megabytes(&policy["wait"],ledger);
    let drain=(host.number("availableMegabytes")+observation::total(ledger,|_|0.)).min(total)-floor-persistent;
    let idle_drain=(drain+(floor/2.).floor()).min(budget_cap-persistent);
    let ceiling=policy["load"].number("perCoreCeiling")*host.number("cores");
    let cpu=active.iter().filter(|grant|charge::idle(&policy["memory"],grant.row,now).is_none()).map(|grant|grant.row.number("cpu")).sum::<Number>();
    let load=if !host.has("load")||host["load"].is_null(){if cpu==0.{Number::INFINITY}else{ceiling-cpu}}
        else{ceiling-host.number("load").max(cpu)};
    (Budget{floor,cap,observed:observed_room,budget,ceiling,drain:drain.min(budget_cap-persistent),idle_drain,load,unmanaged,unrealized,reserve},active)
}

/// 🎰️ How many grants sized below the default (`rampSlot`) may ramp at once: `memory.maximumRamping` or the default cargo reservations (`gates.cargo.megabytes`) that fit above the floor (`cap`), whichever is more.
/// @see ../🟦️.ts (`hostRampSlotsV1`)
pub(super) fn ramp_slots(policy:&Value,cap:Number)->i64{
    policy["memory"].number("maximumRamping").max((cap/policy["gates"]["cargo"].number("megabytes").max(1.)).floor()) as i64
}

fn stretched_end(margin:Number,start:Number,expected:Number)->Number{start+(expected*(10_000.+margin)/10_000.).ceil()}

/// 🌒️ The earliest feasible start of a head of the line: the first estimated end after which it fits and the room left beside it; `None` when it fits now or no release makes it fit.
fn backfill_shadow(now:Number,room:Number,head:Number,releases:&[(Number,Number)])->Option<(Number,Number)>{
    if room>=head{return None;}
    let mut ends:Vec<_>=releases.iter().copied().filter(|(end,megabytes)|*end>now&&*megabytes>0.).collect();
    ends.sort_by(|a,b|a.0.total_cmp(&b.0));
    let mut free=room;
    for (at,(end,megabytes)) in ends.iter().copied().enumerate(){
        free+=megabytes;
        if free>=head&&ends.get(at+1).is_none_or(|next|next.0>end){return Some((end,free-head));}
    }
    None
}

/// 🪂️ How much a later request may reserve while it runs ahead of a head without delaying its shadow: unbounded when it ends before the shadow and the head has not aged, else what fits beside the head at the shadow.
fn backfill_cap(wait:&Value,margin:Number,now:Number,shadow:(Number,Number),need:Number,expected:Option<Number>,head_waited:Number)->Option<Number>{
    if expected.is_some_and(|expected|head_waited<wait.number("agingMilliseconds")&&stretched_end(margin,now,expected)<=shadow.0){return Some(Number::INFINITY);}
    (need<=shadow.1).then_some(shadow.1)
}

/// 🪂️ Whether a request that fits the room now may run ahead of a head although no shadow vouches for it: it is expected to end within `backfillAllowanceMilliseconds` (learned duration, else `backfillAssumedMilliseconds`, plus margin) and the head waited less than `backfillFreezeMilliseconds` (default `agingMilliseconds`).
fn backfill_allowed(wait:&Value,margin:Number,expected:Option<Number>,head_waited:Number)->bool{
    let Some(allowance)=wait.optional("backfillAllowanceMilliseconds") else{return false;};
    let Some(expected)=expected.or_else(||wait.optional("backfillAssumedMilliseconds")) else{return false;};
    head_waited<wait.optional("backfillFreezeMilliseconds").unwrap_or_else(||wait.number("agingMilliseconds"))&&stretched_end(margin,0.,expected)<=allowance
}

fn backfill_releases(margin:Number,now:Number,active:&[Grant<'_>],pending:&[(Number,Number)])->Vec<(Number,Number)>{
    active.iter().filter_map(|grant|{
        let expected=grant.row.optional("expectedMilliseconds")?;
        let end=stretched_end(margin,grant.row.optional("resumedAtMs").unwrap_or_else(||grant.row.number("admittedAtMs")),expected);
        (end>now).then(||(end,(grant.committed.min(grant.held+grant.unrealized)).max(0.)))
    }).chain(pending.iter().copied()).collect()
}

fn backfill_bound(wait:&Value,ledger:&[Value])->Number{
    let mut waits:Vec<_>=ledger.iter().filter_map(|row|row.optional("arrivedAtMs").map(|arrived|row.number("admittedAtMs")-arrived).filter(|time|*time>=0.)).collect();
    if waits.len()<3{return wait.number("bypassMilliseconds");}
    waits.sort_by(Number::total_cmp);
    (2.*waits[waits.len()/2]).max(wait.number("bypassMilliseconds")).min(wait.number("agingMilliseconds"))
}

fn competitors(session:&str,waiter:Waiter<'_>,state:&State<'_>,active:&[Grant<'_>],ordered:&[Waiter<'_>],session_cap:Number,cap:Number,room:Option<Number>)->bool{
    let holds=|session:&str,id:&str|active.iter().filter(|grant|grant.row.named("session")==Some(session)&&grant.row.text("id")!=id).map(|grant|grant.fair_committed).sum::<Number>()
        +state.decisions.iter().filter(|row|row.text("id")!=id&&row.text("verdict")=="admit"&&ordered.iter().any(|other|other.id==row.text("id")&&other.session()==Some(session))).map(reserved).sum::<Number>();
    let least=|waiter:Waiter<'_>|waiter.request.optional("minimumMegabytes").unwrap_or_else(||waiter.need(waiter.min_jobs())).min(cap);
    let holding=holds(session,waiter.id);
    if holding+least(waiter)<=session_cap||holding==0.&&!active.iter().any(|grant|grant.row.named("session")==Some(session)&&grant.row.text("id")!=waiter.id){return false;}
    ordered.iter().copied().any(|other|{
        other.session().is_some_and(|name|name!=session&&other.priority!="lent"&&other.fresh()
            &&!state.decisions.iter().any(|row|row.text("id")==other.id&&row.text("verdict")=="admit")
            &&{let held=holds(name,other.id);held==0.||held+least(other)<=session_cap}&&room.is_none_or(|room|least(other)<=room))
    })
}

pub(super) fn decide(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value],now:Number,cancelled:&dyn Fn()->bool)->Option<Value>{
    decide_with_plan_loans(policy,host,ledger,waiters,now,cancelled,true)
}

/// 🧮 Decides the queue; without `plan_loans` a graph plan borrows no unrealized balance of another ramping grant or of its own process, so a separately paid owner pays for itself.
pub(super) fn decide_with_plan_loans(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value],now:Number,cancelled:&dyn Fn()->bool,plan_loans:bool)->Option<Value>{
    decide_in(policy,host,ledger,waiters,EvaluationContext{now,cancelled},plan_loans)
}

pub(super) fn decide_in(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value],context:EvaluationContext<'_>,plan_loans:bool)->Option<Value>{
    let EvaluationContext{now,cancelled}=context;
    let memory=&policy["memory"];let wait=&policy["wait"];let load_rules=&policy["load"];
    let sampled=host;
    let adjusted=super::admission_host(policy,host);
    let host=&adjusted;
    let soft=conflict(host,policy);let hard=hard(host,policy).or_else(||(host.number("wardenHeldSubjects")>0.).then_some("warden-held"));
    let (b,active)=memory_budget(policy,host,ledger,now);
    let lent_held:Number=active.iter().filter(|grant|grant.row.text("priority")=="lent").map(|grant|grant.committed).sum();
    let aging=wait.number("agingMilliseconds");
    let bypass=wait.number("bypassMilliseconds");
    let max_bypasses=wait.number("maximumBypasses") as usize;
    let head_after=wait.optional("headOfLineMilliseconds");
    let ordered=order(waiters,ledger,&active,now,aging,true);
    let top_ordered=if ordered.iter().any(|row|row.growth&&row.priority=="top"){order(waiters,ledger,&active,now,aging,false)}else{ordered.clone()};
    let relaxed=|waiter:Waiter<'_>|waiter.request.optional("floorMegabytes").zip(waiter.request.optional("minimumMegabytes")).is_some_and(|(floor,minimum)|floor<minimum
        &&(now-waiter.queued()>=head_after.unwrap_or(60_000.).max(waiter.request.number("expectedMilliseconds"))||b.drain<minimum));
    let minimum=|waiter:Waiter<'_>|(if relaxed(waiter){waiter.request.optional("floorMegabytes")}else{waiter.request.optional("minimumMegabytes")}).map(|least|least.min(waiter.need(waiter.min_jobs())));
    let occupied:HashMap<_,_>=ledger.iter().filter_map(|grant|Some((grant.named("exclusiveKey")?,grant.text("id")))).collect();
    let session_cap=memory.optional("sessionCapBasisPoints").map(|basis|fraction(host.number("totalMegabytes"),basis).floor());
    let initial=State::default();
    let headable=|row:Waiter<'_>|row.headable(row.priority=="top")&&!row.occupied_by_other(&occupied)
        &&(now-row.arrived>=aging||!row.session().zip(session_cap).is_some_and(|(session,cap)|competitors(session,row,&initial,&active,&ordered,cap,b.cap,Some(b.observed.min(b.budget)))));
    let fits_machine=|row:Waiter<'_>|minimum(row).unwrap_or_else(||row.need(row.min_jobs()))<=fraction(b.cap,memory.number("budgetBasisPoints")).floor();
    let top=|row:&Waiter<'_>|row.priority=="top"&&headable(*row)&&fits_machine(*row);
    let head=top_ordered.iter().copied().filter(top).filter(|row|now-row.queued()>=aging).min_by(|a,b|a.queued().total_cmp(&b.queued())).or_else(||top_ordered.iter().copied().find(top)).or_else(||head_after.and_then(|threshold|
        ordered.iter().copied().filter(|row|headable(*row)&&now-row.queued()>=threshold).min_by(|a,b|a.queued().total_cmp(&b.queued()))));
    let head_need=head.map_or(0.,|head|minimum(head).unwrap_or_else(||head.need(head.min_jobs())).min(b.cap));
    let line=head.filter(|head|head.priority=="top"||head_need<=b.drain||now-head.queued()<aging&&!head.yields(wait,now));
    let quiet=active.iter().filter(|grant|grant.row.yes("quiet")).count() as i64;
    let cpu=active.iter().filter(|grant|charge::idle(&policy["memory"],grant.row,now).is_none()).map(|grant|grant.row.number("cpu")).sum::<Number>();
    let ramping=|grant:&Value|charge::ramping(memory,grant,now);
    let charge=Charge{memory,share:(b.cap-b.unmanaged).max(0.),now};
    let mut state=State{occupied,room_observed:b.observed,room_budget:b.budget,unmanaged:b.unmanaged,load:b.load,own:cpu,
        active_rampers:active.iter().filter(|grant|grant.row.yes("rampSlot")&&ramping(grant.row)&&!charge::idle_at_gate(memory,grant.row,now)).count() as i64,
        emergency_owners:active.iter().filter(|grant|grant.row["admission"]["reason"]=="override").map(|grant|grant.row.text("id")).collect(),
        quiet_left:memory.number("maximumQuiet")as i64-quiet,soft_left:memory.number("quietSoftStopGrants")as i64-quiet,easy_margin:wait.optional("backfillMarginBasisPoints"),now,..State::default()};
    let backfill=backfill_bound(wait,ledger);
    let reserve_end=wait.optional("starvedMilliseconds").unwrap_or(Number::INFINITY);
    let far_after=wait.optional("farHeadMilliseconds").unwrap_or(Number::INFINITY);
    let far_basis=wait.optional("farHeadBasisPoints");
    let reserve_end_of=|head_megabytes:Number|if far_basis.is_some_and(|basis|b.observed.min(b.budget)*10_000.<head_megabytes*basis){reserve_end.min(far_after)}else{reserve_end};
    let grow:HashSet<_>=waiters.iter().filter(|row|row.yes("upgrade")).map(|row|row["request"].text("id")).collect();
    for grant in &active {
        if let Some(tree)=observation::key(grant.row) {
            let peak=state.managed_trees.entry(tree).or_insert(0.);
            *peak=Number::max(*peak,observed(grant.row));
        }
    }
    let slotted=|operation:&str|policy["operations"].as_array().is_some_and(|rows|rows.iter().any(|row|row.text("name")==operation&&row.has("slotMegabytes")));
    let operations:HashMap<&str,&str>=waiters.iter().map(|row|(row["request"].text("id"),row["request"].text("operation"))).collect();
    for (at,waiter) in ordered.iter().copied().enumerate(){
        if cancelled(){return None;}
        if waiter.occupied_by_other(&state.occupied){
            state.decisions.push(json!({"id":waiter.id,"verdict":"wait","jobs":0,"reservedMegabytes":0,"reason":"occupied"}));
            continue;
        }
        let request=waiter.request;
        let plan=request.text("operation")=="graph-plan"&&request.has("minimumMegabytes");
        let waited=now-waiter.arrived;
        let past=waited>=wait.optional(if waiter.priority=="batch"{"deadlineBatchMilliseconds"}else{"deadlineInteractiveMilliseconds"}).unwrap_or(Number::INFINITY);
        let quiet=request.yes("quiet");let grows=waiter.row.yes("grow")&&waiter.row.yes("upgrade");let elastic=request.yes("elastic");
        let avoids=quiet&&state.soft_left>0;
        let own_child=elastic&&request.named("holder").is_some_and(|id|active.iter().any(|grant|grant.row.text("id")==id));
        let cheap_graph=matches!(request.text("operation"),"graph"|"graph-plan")&&waiter.min_jobs()==1&&host.number("load")+waiter.cpu(1)<=b.ceiling;
        let pause=if avoids{None}else{soft};
        let booked=waiter.row.yes("upgrade").then(||active.iter().find(|grant|grant.row.text("id")==waiter.id).copied()).flatten();
        let rebuild=waiter.row.has("rebuild");
        let replaced=booked.map(|grant|grant.row).or_else(||rebuild.then(||ledger.iter().find(|row|row.text("id")==waiter.id)).flatten());
        let resumed=replaced.filter(|_|booked.is_none()).and_then(|row|Some((observation::key(row)?,observed(row))));
        let held=booked.map_or_else(||{
            let managed=resumed.and_then(|(tree,_)|state.managed_trees.get(&tree)).copied().unwrap_or(0.);
            (replaced.map_or(0.,observed)-managed).max(0.)
        },|grant|grant.held);
        let credit=if booked.is_none()&&replaced.is_some(){held.min(state.unmanaged)}else{0.};
        let share=(b.cap-state.unmanaged).max(0.);
        let credited=(b.cap-state.unmanaged+credit).max(0.);
        let basis=memory.number("budgetBasisPoints");
        let budget_credit=fraction(credited,basis).floor()-fraction(share,basis).floor();
        let owner=waiter.request.text("label").strip_prefix("unit-growth:").filter(|_|waiter.growth).and_then(|id|active.iter().find(|grant|grant.row.text("id")==id));
        let installing=waiter.request.yes("install");
        let (install_observed,install_budget)=if installing {
            active.iter().filter(|grant|!grant.row.yes("footprintUnknown")).fold((0.,0.),|(observed,budget),grant|
                (observed+grant.unrealized,budget+if grant.row["observedMegabytes"].is_null(){grant.committed}else{0.}))
        }else{(0.,0.)};
        let free_observed=state.room_observed+booked.map_or(0.,|grant|grant.unrealized)+owner.map_or(0.,|grant|grant.unrealized)+install_observed;
        let slack=if service(waiter){(b.unmanaged-host.number("unmanagedMegabytes")).max(0.)}else{0.};
        if waiter.measured&&waiter.need(waiter.min_jobs()).min(b.cap)>fraction((b.cap-b.unmanaged).max(0.),basis).floor(){
            state.decisions.push(json!({"id":waiter.id,"verdict":"wait","jobs":0,"reservedMegabytes":0,"reason":"growth-exceeds-host"}));continue;
        }
        let free_budget=state.room_budget+booked.map_or(budget_credit,|grant|grant.committed)+slack+install_budget;
        let free_load=if installing{f64::INFINITY}else{booked.filter(|_|state.load.is_finite()).map_or(state.load,|grant|state.load+host.number("load").max(cpu)-host.number("load").max(cpu-grant.row.number("cpu")))};
        let free_rampers=state.active_rampers-i64::from(booked.is_some_and(|grant|grant.row.yes("rampSlot")&&ramping(grant.row)));
        let essential=(request.yes("essential")&&elastic||request.yes("prerequisite"))&&replaced.is_none()
            &&!active.iter().any(|grant|grant.row["label"]==request["label"]&&grant.row["holder"]==request["holder"]&&grant.row.named("session")==waiter.session()&&grant.row.text("id")!=waiter.id);
        let minimum=minimum(waiter);
        let heavy=super::ladder::heavy_waiter(policy,b.cap,waiter.row,b.drain);
        let heavy_blocked=heavy&&(state.heavy_taken||active.iter().any(|grant|grant.row.text("id")!=waiter.id&&grant.row.yes("heavy")));
        let least=if heavy{waiter.need(waiter.preferred())}else{minimum.unwrap_or_else(||waiter.need(waiter.min_jobs()))};
        let limit=fraction(b.cap,basis).floor();
        let infeasible=least>fraction((b.cap-b.reserve).max(0.),basis).floor();
        let mut turn=Turn{waiter,booked,observed:free_observed,budget:free_budget,install_observed,install_budget,load:free_load,rampers:free_rampers,held,credit,slack,cap:b.cap,limit,drained:b.drain,idle_drained:b.idle_drain,yielding:waiter.yields(wait,now),least,essential,hard,quiet,grows,elastic,backfilling:false,growth:waiter.growth,leads:line.is_some_and(|line|std::ptr::eq(line.row,waiter.row)),resumed,at,rebuild,heavy,heavy_blocked};
        let past_starvation=waited>=wait.optional("starvedMilliseconds").unwrap_or(Number::INFINITY);
        let active_others=active.len().saturating_sub(usize::from(booked.is_some()));
        let working_others=active.iter().filter(|grant|grant.row.text("id")!=waiter.id&&grant.row.text("operation")!="interactive-service").count();
        let slot=policy["operations"].as_array().and_then(|rows|rows.iter().find(|row|row.text("name")==request.text("operation"))).and_then(|row|row.optional("slotMegabytes"));
        if let Some(slot)=slot.filter(|_|!(quiet||elastic||rebuild||waiter.growth||request.yes("prerequisite")||waiter.row.yes("upgrade")||waiter.row.yes("grow"))){
            let held_grants:Vec<_>=active.iter().filter(|grant|grant.row.text("id")!=waiter.id&&!grant.row.yes("quiet")&&slotted(grant.row.text("operation"))).collect();
            let admitted:Vec<_>=state.decisions.iter().filter(|row|row.text("verdict")=="admit"&&row.text("id")!=waiter.id&&operations.get(row.text("id")).is_some_and(|operation|slotted(operation))).collect();
            let running=held_grants.len()+admitted.len();
            let held:Number=held_grants.iter().map(|grant|observed(grant.row).max(reserved(grant.row))).sum::<Number>()+admitted.iter().map(|row|row.number("reservedMegabytes")).sum::<Number>();
            if running as Number>=(limit/slot).floor().max(1.)||running>0&&held+slot>limit{refuse(&mut state,turn,"run-slots",max_bypasses);continue;}
        }
        if !waiter.growth&&!elastic&&waiter.fresh()&&!rebuild&&waited<aging&&waiter.session().zip(session_cap).is_some_and(|(session,cap)|competitors(session,waiter,&state,&active,&ordered,cap,b.cap,Some(state.room_observed.min(state.room_budget)))){
            refuse(&mut state,turn,"session-cap",max_bypasses);continue;
        }
        if plan&&!waiter.row.yes("grow")&&!waiter.row.yes("upgrade")&&!waiter.growth&&active.iter().any(|grant|grant.row.text("operation")=="graph-plan"&&grant.row["pid"]==waiter.row["pid"]&&grant.row.text("id")!=waiter.id
            &&observed(grant.row)*10_000.>=reserved(grant.row)*protocol().number("graphPlanGrowingBasisPoints")){
            refuse(&mut state,turn,"queue-order",max_bypasses);continue;
        }
        let jobs=waiter.min_jobs();
        let need=turn.need(jobs);
        if rebuild&&least>limit{refuse(&mut state,turn,"never",max_bypasses);continue;}
        if let Some(reason)=hard{
            refuse(&mut state,turn,if !rebuild&&replaced.is_none()&&!elastic&&!quiet&&infeasible&&past_starvation{"starved"}else{reason},max_bypasses);continue;
        }
        if !waiter.growth&&state.held_needs.get(waiter.priority).is_some_and(|held|need>b.drain-held-lent_held-state.lent_taken){
            refuse(&mut state,turn,"queue-order",max_bypasses);continue;
        }
        if heavy_blocked{
            wait_for_capacity(&mut state,turn,"queue-order");continue;
        }
        let room=free_observed.min(free_budget);
        let easy=|state:&State<'_>,head:Number,head_waited:Number|{
            if let Some(rule)=wait.get("backfill"){
                let since=now-head_waited;
                let taken:Number=state.decisions.iter().filter(|row|row.text("verdict")=="admit").map(|row|row.number("reservedMegabytes")).sum();
                let ahead:Number=active.iter().filter(|grant|!grant.row.yes("quiet")&&grant.row.number("admittedAtMs")>=since).map(|grant|grant.committed).sum::<Number>()+taken;
                let cold_ahead:Number=active.iter().filter(|grant|!grant.row.yes("quiet")&&grant.row.number("admittedAtMs")>=since&&grant.row.optional("durationMilliseconds").is_none()).count() as Number+state.decisions.iter().filter(|row|row.text("verdict")=="admit"&&waiters.iter().any(|waiter|waiter["request"].text("id")==row.text("id")&&waiter["request"].optional("durationMilliseconds").is_none())).count() as Number;
                let running:Vec<super::horizon::Running>=active.iter().map(|grant|super::horizon::Running{
                    megabytes:grant.row.optional("observedMegabytes").unwrap_or_else(||grant.row.number("reservedMegabytes")),
                    age:(now-grant.row.optional("resumedAtMs").unwrap_or_else(||grant.row.number("admittedAtMs"))).max(0.),
                    duration:grant.row.optional("durationMilliseconds")}).collect();
                return super::horizon::admits(rule,&super::horizon::Facts{need:head,spare:(room+taken).max(0.),drained:b.drain.max(0.),backfilled:ahead,candidate:need,duration:request.optional("durationMilliseconds"),prior:request.optional("priorDurationMilliseconds"),cold_ahead,running:&running}).then_some(Number::INFINITY);
            }
            let margin=state.easy_margin?;
            let expected=request.optional("expectedMilliseconds");
            backfill_shadow(now,room,head,&backfill_releases(margin,now,&active,&state.pending))
                .and_then(|shadow|backfill_cap(wait,margin,now,shadow,need,expected,head_waited))
                .or_else(||backfill_allowed(wait,margin,expected,head_waited).then_some(Number::INFINITY))
        };
        let line=line.filter(|line|!state.decisions.iter().any(|row|row.text("id")==line.id&&row.text("verdict")=="admit"));
        let top_quiet_ahead=quiet&&state.quiet_left>0&&waiter.priority=="top"&&line.is_some_and(|line|line.priority!="top");
        let line_easy=line.filter(|line|!top_quiet_ahead&&line.priority!="top"&&!std::ptr::eq(line.row,waiter.row)&&booked.is_none()&&!elastic&&waiter.priority!="lent")
            .and_then(|line|easy(&state,head_need,now-line.queued()));
        let mut easy_cap=line_easy.unwrap_or(Number::INFINITY);
        if line.is_some_and(|line|line_easy.is_none()&&!top_quiet_ahead&&!line.occupied_by_other(&state.occupied)&&!std::ptr::eq(line.row,waiter.row)&&(waiter.queued()>line.queued()||line.priority=="top")
            &&waiter.priority!="lent"&&!service(waiter)&&!light(waiter)&&!class_flag(waiter.priority,"outranksLine")&&!(wait.yes("interactiveAhead")&&waiter.interactive()&&line.priority=="batch")&&!(plan&&line.request.text("operation")!="graph-plan")
            &&booked.is_none()&&!waiter.growth&&!(line.priority!="top"&&turn.observed_cost(jobs)+head_need<=free_observed&&turn.budget_cost(jobs)+head_need<=free_budget)
            &&!(line.priority!="top"&&now-line.queued()>=wait.optional(if matches!(line.priority,"batch"|"background"|"speculative"){"deadlineBatchMilliseconds"}else{"deadlineInteractiveMilliseconds"}).unwrap_or(Number::INFINITY)
                &&far_basis.is_some_and(|basis|b.observed.min(b.budget)*10_000.<head_need*basis)
                &&now-line.queued()<reserve_end
                &&ledger.iter().filter(|grant|grant.text("id")!=line.id&&grant.number("admittedAtMs")>=line.arrived&&!grant.yes("quiet")).count()+state.decisions.iter().filter(|row|row.text("verdict")=="admit").count()<max_bypasses)
            &&!(line.priority!="top"&&now-line.queued()>=reserve_end_of(head_need)&&!state.decisions.iter().any(|row|row.text("id")==line.id&&row.text("verdict")=="admit")&&need<=b.drain-head_need
                -ledger.iter().filter(|grant|grant.text("id")!=line.id&&grant.number("admittedAtMs")>=line.arrived).map(|grant|charge.committed(grant)).sum::<Number>()
                -state.decisions.iter().filter(|row|row.text("verdict")=="admit").map(reserved).sum::<Number>())){
            refuse(&mut state,turn,"queue-order",max_bypasses);continue;
        }
        if grows{
            if state.blocked||state.waits{refuse(&mut state,turn,"queue-order",max_bypasses);continue;}
            let Some(replaced)=replaced.filter(|grant|!grant.has("grownAtMs")||!ramping(grant))else{refuse(&mut state,turn,"ramp",max_bypasses);continue;};
            if let Some(reason)=soft{refuse(&mut state,turn,reason,max_bypasses);continue;}
            let roomy=|jobs:i64|{let amount=(waiter.need(jobs)+protocol().number("growSpareJobs")*request.number("perJobMegabytes")).min(b.cap);
                (amount-held).max(0.)<=free_observed&&amount.max(held)<=free_budget};
            if let Some(found)=(jobs..=waiter.preferred()).rev().find(|&which|roomy(which)&&waiter.cpu(which)<=free_load).filter(|jobs|*jobs>0){
                admit(&mut state,turn,found,if found<waiter.preferred(){"reduced"}else{"fits"},reserved(replaced).max(turn.need(found)),max_bypasses);
            }else{refuse(&mut state,turn,if roomy(jobs){"load"}else{"memory"},max_bypasses);}
            continue;
        }
        let barred=!waiter.growth&&(!plan||state.plan_barrier)
            &&(state.blocked&&(!quiet||state.quiet_left<=0)||state.reserved&&!quiet&&(active_others>0||state.admitted>0));
        let preferred=waiter.preferred();
        let funded=barred&&rebuild&&booked.is_some_and(|booked|booked.row.yes("retainReservation")
            &&preferred as Number==booked.row.number("jobs")&&waiter.cpu(preferred)==booked.row.number("cpu")
            &&turn.need(preferred)==reserved(booked.row)&&least<=reserved(booked.row)
            &&turn.observed_cost(preferred)<=booked.unrealized&&turn.budget_cost(preferred)<=booked.committed);
        let ahead=(service(waiter)||light(waiter))&&(booked.is_none()||service(waiter)&&rebuild)&&!quiet&&!elastic||wait.yes("interactiveAhead")&&state.barrier.is_some_and(|barrier|!barrier.interactive&&!barrier.aged)
            &&booked.is_none()&&!quiet&&!elastic&&waiter.interactive();
        let can_fill=state.barrier.is_some_and(|barrier|barrier.soft&&booked.is_none()&&!quiet&&!elastic&&waiter.priority!="lent"&&need<=barrier.extra);
        let barrier_easy=if barred&&booked.is_none()&&!elastic&&waiter.priority!="lent"{
            state.barrier.and_then(|barrier|match barrier.head{Head::Need{need:head,waited:head_waited}=>easy(&state,head,head_waited),Head::Strict=>None})
        }else{None};
        if elastic&&(state.blocked||state.waits)||barred&&!funded&&!ahead&&!can_fill&&barrier_easy.is_none(){refuse(&mut state,turn,"queue-order",max_bypasses);continue;}
        if let Some(cap)=barrier_easy{easy_cap=easy_cap.min(cap);}
        let by_horizon=wait.get("backfill").is_some()&&(line_easy.is_some()||barrier_easy.is_some());
        turn.backfilling=barred&&!funded;
        if quiet&&state.plan_growth_waits&&replaced.is_none()&&!waiter.row.yes("upgrade")&&!waiter.row.yes("grow"){refuse(&mut state,turn,"queue-order",max_bypasses);continue;}
        if quiet&&state.quiet_left<=0{refuse(&mut state,turn,"quiet-limit",max_bypasses);continue;}
        if request.yes("rampSlot")&&free_rampers>=ramp_slots(policy,b.cap){refuse(&mut state,turn,"ramp",max_bypasses);continue;}
        if minimum.is_some()&&infeasible&&replaced.is_none()&&!elastic&&!quiet{refuse(&mut state,turn,"never",max_bypasses);continue;}
        if let Some((minimum,replaced))=minimum.zip(replaced).filter(|_|rebuild&&!turn.fits(jobs)&&(pause.is_none()||past)){
            let booking=reserved(replaced).max(need.min(held+free_observed).min(free_budget));
            if booking>=minimum{admit(&mut state,turn,jobs,"shrunk",booking,max_bypasses);continue;}
        }
        if let Some((minimum,replaced))=minimum.zip(replaced).filter(|_|waiter.row.yes("upgrade")&&!rebuild&&booked.is_some()&&!turn.fits(jobs)&&pause.is_none()){
            let booking=need.min(held+free_observed).min(free_budget);
            if booking>=minimum&&booking>reserved(replaced){admit(&mut state,turn,jobs,"shrunk",booking,max_bypasses);continue;}
        }
        let allotted=|candidate:i64|minimum.is_none_or(|floor|turn.need(candidate)>=floor);
        let memory_fits=turn.fits(jobs)&&allotted(jobs);
        let shrinkable=minimum.is_some_and(|minimum|minimum<need)&&replaced.is_none()&&!elastic&&!quiet;
        let lendable=if plan_loans&&plan&&waited>=bypass&&soft.is_none(){active.iter().filter(|grant|grant.row.text("id")!=waiter.id&&!charge::retains(grant.row)&&ramping(grant.row)).map(|grant|grant.unrealized).sum()}else{0.};
        let own_lent=if plan_loans&&plan{active.iter().filter(|grant|grant.row.text("id")!=waiter.id&&grant.row.text("operation")=="graph-plan"&&grant.row["pid"]==waiter.row["pid"]&&!grant.row.yes("quiet")).map(|grant|grant.unrealized).sum()}else{0.};
        let room=free_observed.min(free_budget)+lendable+own_lent;
        let shrunk=if shrinkable&&!memory_fits&&minimum.is_some_and(|minimum|room>=minimum){need.min(room)}else{0.};
        let first=!elastic&&state.own<b.ceiling+host.number("cores")&&waiter.session().is_some_and(|session|!state.sessions.contains(session)
            &&active.iter().all(|grant|grant.row.text("id")==waiter.id||grant.row.named("session")!=Some(session)));
        let mut chosen=if pause.is_none(){(jobs..=preferred).rev().find(|&candidate|turn.fits(candidate)&&allotted(candidate)&&turn.need(candidate)<=easy_cap&&(avoids||own_child||waiter.cpu(candidate)<=free_load)).unwrap_or(0)}else{0};
        if chosen==0&&(pause.is_none()||relaxed(waiter)&&shrunk>0.||shrunk>0.&&(past||active_others==0&&state.admitted==0))
            &&(memory_fits||shrunk>0.)&&(avoids||cheap_graph||first&&replaced.is_none()||state.own-turn.booked_cpu()+waiter.cpu(jobs)<=b.ceiling){chosen=jobs;}
        if chosen>0{
            let (reason,booked)=if shrunk>0.&&chosen==jobs{("shrunk",shrunk)}else{(if by_horizon{"backfilled"}else if chosen<preferred{"reduced"}else{"fits"},turn.need(chosen))};
            admit(&mut state,turn,chosen,reason,booked,max_bypasses);continue;
        }
        let override_due=waited>=load_rules.number("overrideAfterMilliseconds");
        if shrunk>0.&&working_others==0&&state.admitted==0&&override_due{admit(&mut state,turn,jobs,"shrunk",shrunk,max_bypasses);continue;}
        if infeasible&&!memory_fits&&shrunk==0.&&!rebuild&&replaced.is_none()&&!elastic&&!quiet&&past_starvation{refuse(&mut state,turn,"starved",max_bypasses);continue;}
        if !rebuild&&pause.is_none()&&memory_fits&&replaced.is_some(){
            let later: Number=ordered[at+1..].iter().copied().filter(|row|row.fresh()).map(|row|row.cpu(row.min_jobs())).sum();
            let cores=(preferred as Number).min(((b.ceiling-state.own+turn.booked_cpu()-later)/request.number("cpuPerJob")).floor())as i64;
            if cores>=1||first{admit(&mut state,turn,cores.max(1),"reduced",need,max_bypasses);continue;}
        }
        let reason=if !memory_fits{"memory"}else{pause.unwrap_or("load")};
        let emergency_available=state.emergency_available(waiter.id);
        if let Some(replaced)=replaced.filter(|_|emergency_available&&!rebuild&&reason=="memory"&&state.admitted==0&&!quiet
            &&active.iter().all(|grant|grant.row.text("id")==waiter.id||grant.row.yes("quiet")&&grow.contains(grant.row.text("id")))){
            let fitted=need.min(held+free_observed).min(free_budget);
            let per=request.number("perJobMegabytes");
            let units=if per>0.{(preferred as Number).min(((fitted-request.number("fixedMegabytes"))/per).floor()).max(1.)as i64}else{preferred};
            admit(&mut state,turn,units,"override",reserved(replaced).max(fitted.min(turn.need(units))),max_bypasses);
        }else if emergency_available&&(reason!="memory"||pause.is_none()&&!quiet&&turn.waiter.need(turn.waiter.min_jobs())<=host.number("availableMegabytes").min(turn.idle_drained))&&!elastic&&working_others==0&&state.admitted==0&&override_due{
            admit(&mut state,turn,jobs,"override",need,max_bypasses);
        }else{
            refuse(&mut state,turn,reason,max_bypasses);
            if matches!(reason,"memory"|"load")&&!quiet&&!elastic&&class_flag(waiter.priority,"raisesBarrier"){
                let reservable=soft.is_none()&&!infeasible&&waiter.cpu(jobs)<=b.ceiling;
                let drains=reservable&&need<=b.drain;
                if drains&&waiter.measured{state.plan_growth_waits=true;}
                let competing=|grant:&&Value|grant.text("id")!=waiter.id&&grant.number("admittedAtMs")>=waiter.arrived;
                let bypasses=ledger.iter().filter(competing).filter(|grant|!grant.yes("quiet")).count();
                let holding=reservable&&(waited>=bypass||bypasses>=max_bypasses);
                if holding||drains{
                    let newer=||ledger.iter().filter(competing);
                    let credits=observation::credits(newer(),|row|charge.reservation(row));
                    let held: Number=newer().map(|grant|charge.committed_with(grant,credits.get(grant.text("id")).copied().or_else(||grant.optional("observedMegabytes")))).sum();
                    let admitted: Number=state.decisions.iter().filter(|row|row.text("verdict")=="admit").map(reserved).sum();
                    let extra=if drains{b.drain-least.min(need)-held-admitted}else{Number::INFINITY};
                    let soft=waited>=bypass&&(waited<backfill||waited>=reserve_end_of(need.max(head_need)));
                    let interactive=waiter.interactive();let aged=waiter.aged;
                    let head=if waiter.priority=="top"{Head::Strict}else{Head::Need{need:minimum.unwrap_or(Number::INFINITY).min(need),waited}};
                    state.barrier=Some(state.barrier.map_or(Barrier{extra,soft,interactive,aged,head},|old|Barrier{
                        extra:old.extra.min(extra),soft:old.soft&&soft,interactive:old.interactive||interactive,aged:old.aged||aged,head:old.head}));
                    if holding{
                        state.plan_barrier|=request.text("operation")=="graph-plan";
                        if drains{if waited<aging{state.blocked=true;}}else if waited<aging&&!waiter.yields(wait,now){state.reserved=true;}
                    }else if waited<aging{state.heads.push(bypasses);}
                }
            }
        }
    }
    if active.is_empty()&&host.number("wardenHeldSubjects")<=0.&&sampled.number("availableMegabytes")>host.number("availableMegabytes")&&!state.decisions.iter().any(|row|row.text("verdict")=="admit"){
        let room=sampled.number("availableMegabytes")-b.floor;
        let stuck=ordered.iter().copied().filter(|row|row.need(row.min_jobs())<=room&&state.decisions.iter().any(|decision|decision.text("id")==row.id&&decision.text("verdict")=="wait"&&decision.text("reason")=="memory"))
            .min_by(|left,right|left.arrived.total_cmp(&right.arrived));
        if let Some(row)=stuck{
            let need=row.need(row.min_jobs());
            if let Some(slot)=state.decisions.iter_mut().find(|decision|decision.text("id")==row.id){
                *slot=json!({"id":row.id,"verdict":"admit","jobs":row.min_jobs(),"reservedMegabytes":need,"reason":"fits","trace":{"rule":"room","spareMegabytes":room-need,"ahead":0}});
            }
        }
    }
    let mut result=json!({"floorMegabytes":b.floor,"unrealizedMegabytes":b.unrealized.abs(),"headroomMegabytes":b.observed.min(b.budget),
        "binding":if b.budget<b.observed{"budget"}else{"available"},"loadRoom":b.load.is_finite().then_some(b.load),"reachableMegabytes":b.drain,"decisions":state.decisions});
    if host.has("unmanagedMegabytes"){result["unmanagedMegabytes"]=json!(b.unmanaged);}
    let charged=sampled.number("availableMegabytes")-host.number("availableMegabytes");
    if charged>0.{result["chargedMegabytes"]=json!(charged);}
    Some(result)
}

/// 💳️ Prices original roots before admission simulates loans or light-lane grants.
pub(super) fn physical_charges(policy:&Value,host:&Value,ledger:&[Value],now:Number,cancelled:&dyn Fn()->bool)->Option<Value>{
    let mut roots:Vec<Cow<'_,Value>>=Vec::new();
    for row in ledger {
        if cancelled(){return None;}
        if !row.has("nestedIn")&&!row.has("lentSinceMs") {
            roots.push(if row.yes("quiet"){Cow::Owned(super::physical_grant(row.clone()))}else{Cow::Borrowed(row)});
        }
    }
    roots.sort_by(|left,right|left.text("id").encode_utf16().cmp(right.text("id").encode_utf16()));
    if cancelled(){return None;}
    let host=super::admission_host(policy,host);
    let (_,cap,_,unmanaged)=memory_scope(policy,&host);
    let charge=Charge{memory:&policy["memory"],share:(cap-unmanaged).max(0.),now};
    let credits=observation::credits(roots.iter().map(|root|root.as_ref()),|row|charge.reservation(row));
    let mut committed=0.;
    let mut unrealized=0.;
    let mut rows=Vec::with_capacity(roots.len());
    for row in roots.iter().map(|root|root.as_ref()) {
        if cancelled(){return None;}
        let held=credits.get(row.text("id")).copied().or_else(||row.optional("observedMegabytes"));
        let committed_megabytes=charge.committed_with(row,held);
        let unrealized_megabytes=charge.unrealized(row,held.unwrap_or(0.));
        committed+=committed_megabytes;
        unrealized+=unrealized_megabytes;
        let mut detail=json!({
            "id":row["id"],"basis":"grant","reservedMegabytes":reserved(row),"creditedMegabytes":held,
            "committedMegabytes":committed_megabytes,"unrealizedMegabytes":unrealized_megabytes,
        });
        super::integral_numbers(&mut detail);
        rows.push(detail);
    }
    if cancelled(){return None;}
    let mut report=json!({
        "decisionAtMs":now,"activeCount":rows.len(),"truncated":false,
        "committedMegabytes":committed,"unrealizedMegabytes":unrealized,
    });
    super::integral_numbers(&mut report);
    report["rows"]=Value::Array(rows);
    Some(report)
}
