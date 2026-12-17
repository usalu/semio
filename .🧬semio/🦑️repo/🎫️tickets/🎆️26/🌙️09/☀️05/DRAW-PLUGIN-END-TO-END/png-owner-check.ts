import {dirname,join,resolve} from "node:path";
const d=import.meta.dir,lane=resolve(".cache/b/r/m/u/l/p2eb5c/debug/build"),out=join(d,"🗑️generated","png-native");
const dirs=new Set<string>();for await(const file of new Bun.Glob("**/*.{rmeta,dylib}").scan(lane))dirs.add(dirname(join(lane,file)));
const libs=[["semio_framework_value","semio-framework-value/8521061f396ea96a/out/libsemio_framework_value-8521061f396ea96a"],["semio_framework_value_persistent","semio-framework-value-persistent/da3a69027cfb85c4/out/libsemio_framework_value_persistent-da3a69027cfb85c4"],["semio_framework_deflate","semio-framework-deflate/1391a005097733fd/out/libsemio_framework_deflate-1391a005097733fd"],["semio_plugin","semio-plugin/0682d56941014350/out/libsemio_plugin-0682d56941014350"],["semio_s_artifact_draw_drawing_model","semio-s-artifact-draw-drawing-model/0334b06959615d98/out/libsemio_s_artifact_draw_drawing_model-0334b06959615d98"]];
for(const [n,p] of libs)if(!await Bun.file(join(lane,p+".rmeta")).exists())throw Error("missing "+n);
const compiler=process.env.DRAW_VIEWER_RUSTC;if(!compiler)throw Error("missing pinned compiler");
const args=["--edition=2021","-Awarnings","--crate-type=lib","--crate-name","draw_png_candidate","--emit=metadata",join(out,"owner-root.rs"),"-o",join(out,"libdraw_png_candidate.rmeta"),...[...dirs].map(p=>"-Ldependency="+p),...libs.flatMap(([n,p])=>["--extern",n+"="+join(lane,p+".rmeta")])];
const build=Bun.spawnSync([compiler,...args],{stdout:"inherit",stderr:"inherit"});process.exit(build.exitCode??1);
