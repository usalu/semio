import { sceneRuntimeV1 } from "./adapter.ts";
import { createRef } from "react";
import { jsx as reactJsx } from "react/jsx-runtime";
import { cleanup, render } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import Ajv from "ajv";
import { BufferGeometry, Group, Mesh } from "three";
import fixture from "./fixture.json";
const { jsx } = sceneRuntimeV1({ jsx: reactJsx });
afterEach(cleanup);
test("DOM seam lends real scene refs with their actual geometry, transform and parent", () => {
 expect(new Ajv().validate({type:"object",required:["position","scale","name"],properties:{position:{type:"array",minItems:3,maxItems:3,items:{type:"number"}},scale:{type:"array",minItems:3,maxItems:3,items:{type:"number"}},name:{type:"string"}},additionalProperties:false},fixture)).toBe(true);
 const group=createRef<Group>(), mesh=createRef<Mesh>(), geometry=new BufferGeometry();
 const view=render(jsx("group" as never,{ref:group,position:fixture.position,scale:fixture.scale,name:fixture.name,children:jsx("mesh" as never,{ref:mesh,geometry})}));
 expect(group.current).toBeInstanceOf(Group); expect(mesh.current).toBeInstanceOf(Mesh);
 expect(mesh.current!.geometry).toBe(geometry); expect(mesh.current!.parent).toBe(group.current);
 expect(group.current!.position.toArray()).toEqual(fixture.position); expect(group.current!.scale.toArray()).toEqual(fixture.scale); expect(group.current!.name).toBe(fixture.name);
 view.unmount(); expect(group.current).toBeNull(); expect(mesh.current).toBeNull();
});


test("DOM seam refuses an unsupported geometry rather than substituting a scene", () => {
 expect(() => render(jsx("mesh" as never,{geometry:{}}))).toThrow("scene-ref: unsupported geometry");
});
