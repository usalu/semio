import {dirname,join} from 'node:path';
import {fileURLToPath} from 'node:url';
const ticket=dirname(fileURLToPath(import.meta.url));
const graph=join(ticket,'🗑️generated/performance-dec10/draw-remaining-native.json');
const unit=(await Bun.file(graph).json()).graph.units;
const live=['semio_plugin_original_job_ownership','semio_plugin_actor_host','semio_plugin_decl_app','semio_plugin_reactor_tasks','semio_plugin_instance_jobs','semio_plugin_retained_command_operation','semio_plugin_instance_dispatch','semio_plugin_instance_typed_ops','semio_plugin','semio_plugin_reactor_turn'];
const args=['tools','exec','--light','python','--',join(ticket,'check-staged-draw-graph.py'),graph,'.cache/b/r/m/u/l/pf4b90',join(ticket,'🗑️generated/reactor-yield-linked'),'semio_plugin_reactor_turn'];
const env={...process.env,DRAW_GRAPH_LIVE_CRATES:live.join(','),DRAW_GRAPH_LINK_CRATES:unit.filter(x=>x.kind==='library').map(x=>x.name).join(',')};
process.exit(await Bun.spawn(['repo',...args],{env,stdout:'inherit',stderr:'inherit'}).exited);
