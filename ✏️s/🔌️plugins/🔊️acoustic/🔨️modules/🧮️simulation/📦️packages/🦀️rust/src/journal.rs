use crate::{validate_scene, Directivity, Position, Receiver, Scene, Source};

pub const MAX_REVISION: u64 = 9_007_199_254_740_991;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boundary { Left, Right, Front, Back, Floor, Ceiling }
impl Boundary {
    fn index(self) -> usize {
        match self { Self::Left => 0, Self::Right => 1, Self::Front => 2, Self::Back => 3, Self::Floor => 4, Self::Ceiling => 5 }
    }
}

#[derive(Clone, Debug)]
pub enum Change {
    SetDimensions { width: f64, depth: f64, height: f64 },
    SetTemperature { temperature: f64 },
    SetAirAbsorption { relative_humidity: f64, air_absorption: bool },
    ReplaceScene { scene: Scene },
    SetAbsorption { boundary: Boundary, coefficients: [f64; 6] },
    AddSource { source: Source },
    MoveSource { id: String, position: Position },
    SetSourcePower { id: String, power: f64 },
    SetSourceDirectivity { id: String, heading: f64, directivity: Directivity },
    RemoveSource { id: String },
    AddReceiver { receiver: Receiver },
    MoveReceiver { id: String, position: Position },
    SetReceiverHeading { id: String, heading: f64 },
    RemoveReceiver { id: String },
}
#[derive(Clone, Debug)]
pub struct State { pub revision: u64, pub scene: Scene }
#[derive(Clone, Debug)]
pub struct Command { pub expected_revision: u64, pub change: Change }
#[derive(Clone, Debug)]
pub struct Event { pub revision: u64, pub change: Change }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    RevisionConflict { expected: u64, actual: u64 },
    RevisionOverflow,
    InvalidChange(&'static str),
    InvalidScene(Vec<String>),
}
impl State {
    pub fn new(scene: Scene) -> Result<Self, Error> {
        let errors = validate_scene(&scene);
        if errors.is_empty() { Ok(Self { revision: 0, scene }) } else { Err(Error::InvalidScene(errors)) }
    }
}

fn next_revision(revision: u64) -> Result<u64, Error> {
    revision.checked_add(1).filter(|value| *value <= MAX_REVISION).ok_or(Error::RevisionOverflow)
}

fn changed(scene: &Scene, change: &Change) -> Result<Scene, Error> {
    let errors = validate_scene(scene);
    if !errors.is_empty() { return Err(Error::InvalidScene(errors)); }
    let mut result = scene.clone();
    match change {
        Change::SetDimensions { width, depth, height } => { result.room.width = *width; result.room.depth = *depth; result.room.height = *height; }
        Change::SetTemperature { temperature } => result.room.temperature = *temperature,
        Change::SetAirAbsorption { relative_humidity, air_absorption } => { result.room.relative_humidity = *relative_humidity; result.room.air_absorption = *air_absorption; }
        Change::ReplaceScene { scene } => result = scene.clone(),
        Change::SetAbsorption { boundary, coefficients } => result.room.boundaries[boundary.index()] = *coefficients,
        Change::AddSource { source } => {
            if result.sources.iter().any(|item| item.id == source.id) { return Err(Error::InvalidChange("source already exists")); }
            result.sources.push(source.clone());
        }
        Change::MoveSource { id, position } => result.sources.iter_mut().find(|item| item.id == *id).ok_or(Error::InvalidChange("source not found"))?.position = *position,
        Change::SetSourcePower { id, power } => result.sources.iter_mut().find(|item| item.id == *id).ok_or(Error::InvalidChange("source not found"))?.power = *power,
        Change::SetSourceDirectivity { id, heading, directivity } => { let source = result.sources.iter_mut().find(|item| item.id == *id).ok_or(Error::InvalidChange("source not found"))?; source.heading = *heading; source.directivity = *directivity; }
        Change::RemoveSource { id } => {
            let index = result.sources.iter().position(|item| item.id == *id).ok_or(Error::InvalidChange("source not found"))?;
            result.sources.remove(index);
        }
        Change::AddReceiver { receiver } => {
            if result.receivers.iter().any(|item| item.id == receiver.id) { return Err(Error::InvalidChange("receiver already exists")); }
            result.receivers.push(receiver.clone());
        }
        Change::MoveReceiver { id, position } => result.receivers.iter_mut().find(|item| item.id == *id).ok_or(Error::InvalidChange("receiver not found"))?.position = *position,
        Change::SetReceiverHeading { id, heading } => result.receivers.iter_mut().find(|item| item.id == *id).ok_or(Error::InvalidChange("receiver not found"))?.heading = *heading,
        Change::RemoveReceiver { id } => {
            let index = result.receivers.iter().position(|item| item.id == *id).ok_or(Error::InvalidChange("receiver not found"))?;
            result.receivers.remove(index);
        }
    }
    let errors = validate_scene(&result);
    if errors.is_empty() { Ok(result) } else { Err(Error::InvalidScene(errors)) }
}

pub fn decide(state: &State, command: &Command) -> Result<Event, Error> {
    if command.expected_revision != state.revision { return Err(Error::RevisionConflict { expected: state.revision, actual: command.expected_revision }); }
    let revision = next_revision(state.revision)?;
    changed(&state.scene, &command.change)?;
    Ok(Event { revision, change: command.change.clone() })
}

pub fn apply(state: &State, event: &Event) -> Result<State, Error> {
    let expected = next_revision(state.revision)?;
    if event.revision != expected { return Err(Error::RevisionConflict { expected, actual: event.revision }); }
    Ok(State { revision: event.revision, scene: changed(&state.scene, &event.change)? })
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::{default_scene, Position, Source};

    #[test]
    fn fixture_sequence_replays_and_conflicts_are_atomic() {
        let initial = State::new(default_scene()).unwrap();
        let changes = [
            Change::SetAbsorption { boundary: Boundary::Left, coefficients: [0.1,0.2,0.3,0.4,0.5,0.6] },
            Change::AddSource { source: Source { id:"speaker-2".into(), position:Position{x:3.0,y:3.0,z:1.0}, power:2.0, heading:0.0, directivity:Directivity::Omni } },
            Change::MoveReceiver { id:"receiver-1".into(), position:Position{x:7.0,y:5.0,z:1.5} },
        ];
        let mut current = initial.clone();
        let mut events = Vec::new();
        for change in changes {
            let event = decide(&current, &Command { expected_revision:current.revision, change }).unwrap();
            current = apply(&current, &event).unwrap();
            events.push(event);
        }
        assert_eq!(current.revision, 3);
        assert_eq!(current.scene.sources.len(), 2);
        assert_eq!(current.scene.receivers[0].position, Position{x:7.0,y:5.0,z:1.5});
        let replayed = events.iter().try_fold(initial, |s,e| apply(&s,e)).unwrap();
        assert_eq!(replayed.scene.room.boundaries[0], [0.1,0.2,0.3,0.4,0.5,0.6]);
        assert_eq!(replayed.scene.receivers[0].position, current.scene.receivers[0].position);
        let stale = Command {expected_revision:0,change:Change::RemoveSource{id:"source-1".into()}};
        assert!(matches!(decide(&current,&stale),Err(Error::RevisionConflict{..})));
        assert!(apply(&current,&events[0]).is_err());
        assert_eq!(current.revision,3);
    }

    #[test]
    fn invalid_changes_leave_the_original_untouched() {
        let state = State::new(default_scene()).unwrap();
        let cases = [
            Change::SetDimensions{width:0.5,depth:8.0,height:3.0},
            Change::SetAbsorption{boundary:Boundary::Floor,coefficients:[2.0;6]},
            Change::RemoveSource{id:"source-1".into()},
            Change::RemoveReceiver{id:"receiver-1".into()},
            Change::MoveReceiver{id:"missing".into(),position:Position{x:1.0,y:1.0,z:1.0}},
            Change::AddSource{source:state.scene.sources[0].clone()},
        ];
        for change in cases { assert!(decide(&state,&Command{expected_revision:0,change}).is_err()); }
        assert_eq!(state.scene.sources.len(),1);
        assert_eq!(state.scene.room.width,10.0);
    }
    #[test]
    fn stable_ids_and_revision_limit_are_enforced() {
        let mut state = State::new(default_scene()).unwrap();
        let changes = [
            Change::SetDimensions { width: 12.0, depth: 9.0, height: 4.0 },
            Change::MoveSource { id: "source-1".into(), position: Position { x: 3.0, y: 3.0, z: 1.0 } },
            Change::SetSourcePower { id: "source-1".into(), power: 3.0 },
            Change::AddSource { source: Source { id: "source-2".into(), position: Position { x: 4.0, y: 3.0, z: 1.0 }, power: 1.0, heading: 0.0, directivity: Directivity::Omni } },
            Change::RemoveSource { id: "source-2".into() },
            Change::AddReceiver { receiver: Receiver { id: "receiver-2".into(), position: Position { x: 8.0, y: 6.0, z: 1.0 }, heading: 0.0 } },
            Change::RemoveReceiver { id: "receiver-2".into() },
        ];
        for change in changes {
            let event = decide(&state, &Command { expected_revision: state.revision, change }).unwrap();
            state = apply(&state, &event).unwrap();
        }
        assert_eq!(state.revision, 7);
        assert_eq!(state.scene.sources[0].power, 3.0);
        assert_eq!(state.scene.sources[0].id, "source-1");
        assert_eq!(state.scene.receivers.len(), 1);
        state.revision = MAX_REVISION;
        let command = Command { expected_revision: MAX_REVISION, change: Change::SetSourcePower { id:"source-1".into(), power:2.0 } };
        assert_eq!(decide(&state, &command).unwrap_err(), Error::RevisionOverflow);
    }

    #[test]
    fn temperature_and_scene_replacement_are_revision_checked() {
        let state = State::new(default_scene()).unwrap();
        let event = decide(&state, &Command { expected_revision:0, change:Change::SetTemperature { temperature:30.0 } }).unwrap();
        let changed = apply(&state,&event).unwrap();
        assert_eq!(changed.scene.room.temperature,30.0);
        let mut scene = default_scene(); scene.room.temperature = 35.0; scene.room.width = 12.0;
        let command = Command { expected_revision:1, change:Change::ReplaceScene { scene:scene.clone() } };
        let event = decide(&changed,&command).unwrap();
        assert_eq!(apply(&changed,&event).unwrap().scene.room.temperature,35.0);
        scene.room.temperature = 51.0;
        assert!(decide(&changed,&Command { expected_revision:1, change:Change::ReplaceScene{scene} }).is_err());
        assert_eq!(state.scene.room.temperature,20.0);
        assert!(decide(&changed,&Command {expected_revision:0,change:Change::SetTemperature{temperature:25.0}}).is_err());
    }

    #[test]
    fn receiver_heading_is_validated_and_revision_checked() {
        let state = State::new(crate::default_scene()).unwrap();
        let command = Command { expected_revision:0, change:Change::SetReceiverHeading { id:"receiver-1".into(), heading:90.0 } };
        let event = decide(&state, &command).unwrap();
        let next = apply(&state, &event).unwrap();
        assert_eq!(next.revision,1);
        assert_eq!(next.scene.receivers[0].heading,90.0);
        assert_eq!(crate::simulate(&next.scene).unwrap().pairs[0].receiver_heading,90.0);
        assert!(decide(&next,&command).is_err());
        for heading in [f64::NAN,f64::INFINITY,180.01,-180.01] {
            let command = Command { expected_revision:0, change:Change::SetReceiverHeading { id:"receiver-1".into(), heading } };
            assert!(decide(&state,&command).is_err());
        }
        let command = Command { expected_revision:0, change:Change::SetReceiverHeading { id:"missing".into(), heading:0.0 } };
        assert!(decide(&state,&command).is_err());
        for heading in [-180.0,180.0] {
            let command = Command { expected_revision:0, change:Change::SetReceiverHeading { id:"receiver-1".into(), heading } };
            assert!(decide(&state,&command).is_ok());
        }
    }

}
