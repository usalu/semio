export const keyboardEscapeSelectorsV1=Object.freeze({
 canvas:'[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"] canvas',
 surface:'[data-surface-role="editor"] [data-drawing-surface]',
 pen:'[id="pen"]',
 status:'[id="drawing-composite"] [data-slot="engagement-status"]'
});

/** ⌨️ Checks that Escape cancels a keyboard draft without adding an undo event. */
export async function keyboardEscapeJourneyV1(port,fixture,modifier){
 const check=async(index)=>{await port.phase(fixture.phases[index]);await port.layers(fixture.expected[index]);};
 await check(0);await port.phase(fixture.phases[1]);for(const key of fixture.initial)await port.press(key);await port.layers(fixture.expected[1]);
 await port.phase(fixture.phases[2]);for(const key of fixture.draft)await port.press(key);await port.layers(fixture.expected[2]);
 await port.phase(fixture.phases[3]);await port.press(modifier+'+z');await port.layers(fixture.expected[3]);
 await port.phase(fixture.phases[4]);await port.press(modifier+'+Shift+z');await port.layers(fixture.expected[4]);
}
