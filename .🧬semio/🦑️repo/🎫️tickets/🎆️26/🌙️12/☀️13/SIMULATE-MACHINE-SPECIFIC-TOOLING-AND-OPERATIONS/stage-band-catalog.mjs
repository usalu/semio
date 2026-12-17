import fs from 'node:fs/promises';
import { createPatch } from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const file='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🧩️extensions/🪵️wood/🦀️.rs';
const source=await fs.readFile(file,'utf8');
const start=source.indexOf('        machine("bandSaw"'), end=source.indexOf('        machine("chainSaw"',start);
if(start<0||end<0)throw Error('catalogue anchors');
const before=source.slice(start,end);
const after=`        machine("bandSaw", ("Band Saw", "Bandsäge"), ("Wood band saw for curves, resawing and irregular stock.", "Holzbandsäge für Kurven, Auftrennen und unregelmäßiges Material."), "scissors", vec![capability(
            "curveCut", ("Curve Cut", "Kurvenschnitt"), ("Cuts a circular contour through adjacent edges of timber.", "Schneidet eine Kreiskontur zwischen benachbarten Holzkanten."),
            MeasureRecipe::BandSawCurve { kerf: s("kerf"), blade_width: s("bladeWidth"), minimum_radius: s("minimumRadius"), throat_depth: s("throatDepth"), max_cut_height: s("maxCutHeight") },
            vec![length("kerf", ("Kerf", "Schnittfuge"), 0.0015, 0.0005, 0.004, 0.0001), length("bladeWidth", ("Blade Width", "Blattbreite"), 0.006, 0.003, 0.025, 0.001), length("minimumRadius", ("Minimum Radius", "Mindestradius"), 0.03, 0.005, 0.2, 0.005), length("throatDepth", ("Throat Depth", "Ausladung"), 0.44, 0.2, 0.7, 0.01), length("maxCutHeight", ("Max Cut Height", "Maximale Schnitthöhe"), 0.3, 0.1, 0.5, 0.01)],
            vec![error("stockHeight", stock(Height), AtMost, param("maxCutHeight"), 1.0, TOO_TALL), warning("thinStock", stock(MinDimension), AtLeast, constant(0.01), 1.0, ("Very thin stock vibrates and burns on the band blade.", "Sehr dünnes Material vibriert und verbrennt am Sägeband."))],
            (30.0, 0.0))]),
`;
await fs.writeFile(new URL('./band-catalog.patch',import.meta.url),createPatch(file,source,source.slice(0,start)+after+source.slice(end)));console.log('catalog staged');
