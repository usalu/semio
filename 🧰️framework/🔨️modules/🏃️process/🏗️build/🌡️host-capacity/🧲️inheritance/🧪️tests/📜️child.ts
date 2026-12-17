import {hostCapacityInheritanceV1,readHostCapacityPolicyV1} from "../../🟦️.ts";

const {SEMIO_HOST_CAPACITY_GRANT:_grant,SEMIO_HOST_CAPACITY_PLAN:_plan,INHERITANCE_TEST_POLICY:policy,...environment}=process.env;
process.stdout.write(JSON.stringify(hostCapacityInheritanceV1(environment,readHostCapacityPolicyV1(JSON.parse(policy!)))));
