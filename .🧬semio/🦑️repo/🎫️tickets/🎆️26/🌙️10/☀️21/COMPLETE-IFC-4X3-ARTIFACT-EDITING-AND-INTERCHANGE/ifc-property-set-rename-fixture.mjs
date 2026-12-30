import assert from "node:assert/strict";

export function propertySetRenameFixture(text, scalar, scenario) {
  assert.deepEqual([scalar.product, scalar.set, scalar.relation], [scenario.product, scenario.set, scenario.relation]);
  const rows = scalar.properties.map(property => {
    const value = property.type === "IFCBOOLEAN" ? "." + property.source + "." : property.source;
    return "#" + property.id + "=IFCPROPERTYSINGLEVALUE('" + property.name + "',$," + property.type + "(" + value + ")," + (property.id === 17 ? "#22" : "$") + ");";
  });
  rows.push("#20=IFCPROPERTYSET('0PPPPPPPPPPPPPPPPPPPPP',$,'" + scenario.before + "',$,(#17,#18,#19));", "#21=IFCRELDEFINESBYPROPERTIES('0RRRRRRRRRRRRRRRRRRRRR',$,$,$,(#16),#20);", "#22=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);");
  const tail = text.lastIndexOf("ENDSEC;");
  assert.ok(tail > 0);
  const original = Buffer.from(text.slice(0, tail) + rows.join("\n") + "\n" + text.slice(tail));
  const before = Buffer.from("#20=IFCPROPERTYSET('0PPPPPPPPPPPPPPPPPPPPP',$,'" + scenario.before + "',$,(#17,#18,#19));");
  const after = Buffer.from(before.toString().replace(scenario.before, scenario.after));
  assert.equal(original.toString().split(before.toString()).length, 2);
  const edited = Buffer.from(original.toString().replace(before.toString(), after.toString()));
  return { tail, original, before, edited };
}
