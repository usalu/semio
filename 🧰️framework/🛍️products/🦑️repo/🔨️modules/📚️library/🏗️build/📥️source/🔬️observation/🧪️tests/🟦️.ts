import {verifyFiniteInputV1} from "../../../../../../../../🔨️modules/🏃️process/🔌️stdio/🧪️tests/input.ts";
import schema from "../🔣️.json" with {type:"json"};
import cases from "./input-transport.json" with {type:"json"};

verifyFiniteInputV1(process.env.SEMIO_TEST_GRAPH_WORKER,schema.definitions.Worker.const,cases);
