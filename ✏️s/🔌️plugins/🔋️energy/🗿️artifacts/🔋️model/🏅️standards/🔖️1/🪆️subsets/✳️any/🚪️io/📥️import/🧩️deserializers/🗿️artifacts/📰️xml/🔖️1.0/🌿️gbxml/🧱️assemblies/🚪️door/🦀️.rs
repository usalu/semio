//! 🚪️ The construction of a gbXML door: its own `constructionIdRef`, else one massless layer from its `U-value`, else that of its wall.

use super::*;

impl Assemblies {
    pub fn door_construction(&mut self, context: &mut Context, model: &mut Model, element: &Element, door: &str, host: EntityId) -> EntityId {
        if let Some(found) = element.attr("constructionIdRef").and_then(|id| self.by_id.get(id)).copied() {
            if element.child("U-value").is_some() {
                context.notice("gbxml.door.u-value-unused", "Opening", door, "its own U-value is not used, the referenced construction counts", "sein eigener U-Wert wird nicht verwendet, es gilt der genannte Aufbau");
            }
            return found;
        }
        let u_value = context.quantity(element, "U-value", Quantity::Transmittance, "WPerSquareMeterK", "Opening", door).filter(|u_value| *u_value > 0.0);
        let Some(u_value) = u_value else {
            context.notice("gbxml.door.construction-assumed", "Opening", door, "states no usable construction or U-value; it takes the construction of its surface", "nennt keinen verwendbaren Aufbau und keinen U-Wert; sie übernimmt den Aufbau ihrer Fläche");
            return host;
        };
        let resistance = (1.0 / u_value - FILM_RESISTANCE_M2K_W).max(0.001);
        context.notice("gbxml.door.from-u-value", "Opening", door, format!("one massless layer of {resistance:.3} m2K/W stands in for U = {u_value:.3} W/m2K"), format!("eine masselose Schicht mit {resistance:.3} m2K/W ersetzt U = {u_value:.3} W/m2K"));
        let layer = context.names.unique("Material", &format!("{door} door layer"));
        let material = add_material(model, layer, resistance * NO_MASS_CONDUCTIVITY_W_M_K, NO_MASS_CONDUCTIVITY_W_M_K, 0.0, 0.0);
        add_construction(model, &mut context.names, &format!("{door} door"), vec![material])
    }
}
