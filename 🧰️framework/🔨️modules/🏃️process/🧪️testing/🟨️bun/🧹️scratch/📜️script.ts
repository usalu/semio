/** 🧹️ Test preload: every test process gets a private scratch directory below the declared scratch home as its temporary directory and removes it when it ends, and names it as `SEMIO_TEST_ARTIFACT_DIR` when the harness did not declare an artifact root (a plain `bun test` needs no set-up), so no test leaves entries in the (RAM backed on many hosts) operating system temporary directory and a killed process is swept by `repo cache gc`.
 * @see ../../../🧹️scratch/🟦️.ts */
import {setDefaultTimeout} from "bun:test";
import {tmpdir} from "node:os";
import {isolateProcessScratchV1} from "../../../🧹️scratch/🟦️.ts";

const scratch=isolateProcessScratchV1({root:import.meta.dir});
process.env.SEMIO_TEST_ARTIFACT_DIR??=scratch??process.env.TMPDIR??tmpdir();

/** ⏳️ The per-test timeout of every test process: tests that spawn `python3`, `git` or other children take many seconds on a loaded host, so the 5 s default of bun never decides their verdict; a test file that needs more sets its own. */
export const testTimeoutMillisecondsV1=120_000;
setDefaultTimeout(testTimeoutMillisecondsV1);
