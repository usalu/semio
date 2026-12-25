import { installStaticRoutesV1, type StaticSiteManifest } from "../../🛰️routes/🟦️.ts";
import { startStaticSiteV1 } from "../🟦️.ts";

declare const __SEMIO_SITE__: StaticSiteManifest;

installStaticRoutesV1(__SEMIO_SITE__);
void startStaticSiteV1(__SEMIO_SITE__);
