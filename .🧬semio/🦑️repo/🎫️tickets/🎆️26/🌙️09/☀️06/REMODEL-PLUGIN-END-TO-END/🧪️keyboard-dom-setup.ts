import { cleanup } from "@testing-library/react";
import { afterEach } from "vitest";

if (!Element.prototype.scrollIntoView) Element.prototype.scrollIntoView = () => {};
afterEach(cleanup);
