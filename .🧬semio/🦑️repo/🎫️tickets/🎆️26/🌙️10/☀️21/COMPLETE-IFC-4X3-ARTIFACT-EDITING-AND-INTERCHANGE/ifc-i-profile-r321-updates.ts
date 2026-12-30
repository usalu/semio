/** 🧱 Compose the inspector proof over the authenticated R321 sources. */
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {app,edition,r321DomainUpdates} from "./ifc-r321-domain-updates.ts";
import {materialPanel} from "./ifc-material-pager-focus-overlay.ts";
import {iProfileInspectorSource,iProfilePanelSource} from "./ifc-i-profile-inspector-overlay.ts";
const inspector=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/material-inspector.ts");
export function iProfileR321Updates(){const {updates}=r321DomainUpdates(readFileSync(app,"utf8"),readFileSync(edition,"utf8"),readFileSync(materialPanel,"utf8"));updates.set(inspector,iProfileInspectorSource(readFileSync(inspector,"utf8")));updates.set(materialPanel,iProfilePanelSource(updates.get(materialPanel)!));return updates}
