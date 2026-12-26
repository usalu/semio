"""↩️ `apply.py --remove`: takes the replay batch out of a tree again, leaving every other change of the two files."""
import pathlib, re


def cut(text, start, end):
    a = text.find(start)
    if a < 0:
        return text
    return text[:a] + text[text.index(end, a):]


def remove(main, law):
    main = main.replace('            turns_per_step: ARTIFACT_STORE_REPLAY_TURNS_PER_STEP,\n', '').replace('    pub turns_per_step: usize,\n', '')
    main = cut(main, '/// 🎡️ The most replay turns one job step takes', '#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Phase {')
    main = cut(main, '    /// 🎡️ Takes replay turns while each moves something', '    pub fn turn(&mut self, cx: &mut StepContext<\'_>) -> Turn {')
    main = main.replace('let turn=self.turns(cx);', 'let turn=self.turn(cx);')
    law = law.replace('''    let mut initializer = Initializer::new(envelope, SCHEMA, OperationId(7), Generation(3), ActorId(ACTOR.into()));
    initializer.turns_per_step = 1;
    initializer
''', '    Initializer::new(envelope, SCHEMA, OperationId(7), Generation(3), ActorId(ACTOR.into()))\n')
    for start in ('static TICKING_CLOCK_US', '#[semio_framework_async_macros::async_test]\nasync fn a_job_step_takes_many_turns'):
        law = cut(law, start, '#[semio_framework_async_macros::async_test]\nasync fn supersession_replacement_and_withdrawal')
    law = re.sub(r' fn with_stock\(operation:[^\n]*Self::with_stock_on[^\n]*\n fn with_clock[^\n]*\n', '', law)
    law = law.replace(' fn with_stock_on(operation:OperationId,generation:Generation,items:usize,clock:fn()->Option<u64>)->Self{', ' fn with_stock(operation:OperationId,generation:Generation,items:usize)->Self{').replace('stock,clock,u64::MAX,1<<24)),decoder', 'stock,||Some(1),u64::MAX,1<<24)),decoder')
    return main, law
