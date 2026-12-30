import {expect,test} from "bun:test";
import Ajv from "ajv";
import postcss from "postcss";
import {readFileSync} from "node:fs";
import {assertReducedMotionStylesV1} from "./wfc-reduced-motion.ts";
import cases from "./wfc-reduced-motion-cases.json" with {type:"json"};

test("reduced motion computed style cases have the declared shape and verdict",()=>{
 const validate=new Ajv({strict:true}).compile({type:"object",additionalProperties:false,required:["name","style","valid"],properties:{name:{type:"string"},valid:{type:"boolean"},style:{type:"object",additionalProperties:false,required:["animationDuration","animationIterationCount","transitionDuration","scrollBehavior"],properties:{animationDuration:{type:"string"},animationIterationCount:{type:"string"},transitionDuration:{type:"string"},scrollBehavior:{type:"string"}}}}});
 for(const row of cases){expect(validate(row),row.name).toBe(true);if(row.valid)expect(()=>assertReducedMotionStylesV1(row.style),row.name).not.toThrow();else expect(()=>assertReducedMotionStylesV1(row.style),row.name).toThrow();}
});


test("the release assertion matches the authored scoped CSS contract",()=>{
 const css=postcss.parse(readFileSync("🧰️framework/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css","utf8"));
 let found=false;
 css.walkRules(rule=>{if(!rule.selectors.includes('.semio-scope[data-reduced-motion="reduce"] *'))return;found=true;
  const declarations=new Map<string,string>();rule.walkDecls(declaration=>{if(declaration.important)declarations.set(declaration.prop,declaration.value);});
  expect(Object.fromEntries(declarations)).toEqual({"animation-duration":"0.01ms","animation-iteration-count":"1","transition-duration":"0.01ms","scroll-behavior":"auto"});
  expect(()=>assertReducedMotionStylesV1({animationDuration:declarations.get("animation-duration")!,animationIterationCount:declarations.get("animation-iteration-count")!,transitionDuration:declarations.get("transition-duration")!,scrollBehavior:declarations.get("scroll-behavior")!})).not.toThrow();
 });
 expect(found).toBe(true);
});
