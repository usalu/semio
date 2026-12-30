import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import Ajv from "ajv";
import fixture from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🔺️diff/📷️photo-camera/🔣️.json" with { type: "json" };

const read = file => readFileSync(new URL(file,import.meta.url),"utf8");
test("a photo camera assignment and removal use the same mounted semantic mutation", () => {
    const schema = JSON.parse(read("../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📷change-image-camera/🧬️schema/🔣️.json"));
    const validate = new Ajv({strict:false,validateFormats:false}).compile(schema);
    const target = {mutation:"changeImageCamera", objectId:"stock", imageId:"photo"};
    assert.ok(validate({...target,camera:fixture.camera}));
    assert.ok(validate(target));
    assert.equal(validate({...target,camera:{...fixture.camera,verticalFieldOfView:0}}),false);
    assert.equal(validate({...target,camera:{...fixture.camera,rotation:[1,0,0]}}),false);
    const aggregate = read("../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs");
    const binary = read("../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/🦀️.rs");
    const text = read("../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/🧬️mutations/🦀️.rs");
    assert.match(aggregate,/ChangeImageCamera\(ChangeImageCamera\)/u);
    assert.match(binary,/\("ChangeImageCamera", 13\)/u);
    assert.match(text,/\("ChangeImageCamera", "change-image-camera"\)/u);
});
