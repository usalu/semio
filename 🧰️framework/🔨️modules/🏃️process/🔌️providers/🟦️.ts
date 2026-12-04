import { createRequire } from "node:module";
import { dirname, isAbsolute, relative, resolve, sep } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { validateJsonSchemaSubset } from "../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

/** 🔌️ Environment variable in which the issuing parent designates provider modules; its name is fixed by the schema. */
export const SCRIPT_PROVIDERS_ENV: string = schema.definitions.Environment.const;
const PROVIDER_EXPORT: string = schema.definitions.Export.const;

/** 🌳️ The implementation root every process runs from: the checkout, snapshot or workspace that holds this very module, four directories above it; designated modules are always resolved against it so module identity is never split across checkouts. */
export const SCRIPT_PROVIDER_ROOT_V1: string = resolve(dirname(fileURLToPath(import.meta.url)), "../../../..");

/** 📨️ Designates the module implementing each named framework-owned port as a slash-separated path relative to the implementation root. */
export type ScriptProviderMapV1 = Readonly<{ version: 1; providers: Readonly<Record<string, string>> }>;
declare const brand: unique symbol;
/** 🏷️ Names one framework-owned port and the exact functions its implementation must expose. */
export interface ScriptProviderTokenV1<Provider extends object> { readonly name: string; readonly methods: readonly (keyof Provider & string)[]; readonly [brand]?: Provider }

const loading = new Map<string, Promise<object>>();
const loaded = new Map<string, object>();
const requireModule = createRequire(import.meta.url);

function within(name: string, path: string, root: string): string {
  const distance = relative(root, path);
  if (distance === "" || distance === ".." || distance.startsWith(".." + sep) || isAbsolute(distance)) throw Error(`Script provider ${name} lies outside the implementation root ${root}; Skript-Provider ${name} liegt ausserhalb der Implementierungswurzel ${root}`);
  return distance.split(sep).join("/");
}

function providerPath(name: string, designated: string, root: string): string {
  const path = resolve(root, ...designated.split("/"));
  within(name, path, root);
  return path;
}

function admitProvider<Provider extends object>(token: ScriptProviderTokenV1<Provider>, module: Readonly<Record<string, unknown>>): Provider {
  const provider = module[PROVIDER_EXPORT];
  if (provider === null || typeof provider !== "object") throw Error(`Script provider ${token.name} must export ${PROVIDER_EXPORT}`);
  for (const method of token.methods) if (typeof (provider as Readonly<Record<string, unknown>>)[method] !== "function") throw Error(`Script provider ${token.name} lacks ${method}`);
  return provider as Provider;
}

/** 🧩️ Declares a port; the implementation stays outside the framework and is designated at run time. */
export function defineScriptProviderV1<Provider extends object>(name: string, methods: readonly (keyof Provider & string)[]): ScriptProviderTokenV1<Provider> {
  if (validateJsonSchemaSubset(schema.properties.providers.propertyNames, name).length || !methods.length) throw Error("Closed script provider port declaration required");
  return Object.freeze({ name, methods: Object.freeze([...methods]) });
}

/** 🔐️ Admits the designation an issuing parent wrote into a child environment. */
export function readScriptProviderMapV1(environment: Readonly<Record<string, string | undefined>>): ScriptProviderMapV1 {
  const wire = environment[SCRIPT_PROVIDERS_ENV];
  if (wire === undefined) throw Error(`Script provider designation required in ${SCRIPT_PROVIDERS_ENV}`);
  let value: unknown;
  try { value = JSON.parse(wire); } catch { throw Error("Complete script provider designation required"); }
  if (validateJsonSchemaSubset(schema, value).length) throw Error("Complete script provider designation required");
  return value as ScriptProviderMapV1;
}

/** 📤️ Authors the child environment value that designates provider modules; absolute module paths are made relative to the implementation root and refused outside it. */
export function writeScriptProviderMapV1(providers: Readonly<Record<string, string>>, root: string = SCRIPT_PROVIDER_ROOT_V1): string {
  const designated = Object.fromEntries(Object.entries(providers).map(([name, path]) => [name, isAbsolute(path) ? within(name, resolve(path), root) : path]));
  const map: ScriptProviderMapV1 = { version: 1, providers: designated };
  if (validateJsonSchemaSubset(schema, map).length) throw Error("Complete script provider designation required");
  return JSON.stringify(map);
}

/** 📥️ Loads and checks the designated implementation of one port exactly once per module. */
export async function loadScriptProviderV1<Provider extends object>(token: ScriptProviderTokenV1<Provider>, environment: Readonly<Record<string, string | undefined>> = process.env, root: string = SCRIPT_PROVIDER_ROOT_V1): Promise<Provider> {
  const designated = readScriptProviderMapV1(environment).providers[token.name];
  if (designated === undefined) throw Error(`Script provider ${token.name} is not designated`);
  const path = providerPath(token.name, designated, root);
  const key = token.name + "\0" + path, ready = loaded.get(key);
  if (ready) return ready as Provider;
  let pending = loading.get(key);
  if (!pending) {
    pending = import(pathToFileURL(path).href).then((module: Readonly<Record<string, unknown>>) => {
      const provider = admitProvider(token, module);
      loaded.set(key, provider);
      return provider;
    });
    loading.set(key, pending);
    pending.catch(() => { loading.delete(key); });
  }
  return await pending as Provider;
}

/** ⚡️ Loads the same designated implementation synchronously for ports whose functions are synchronous; the module must not use top-level await. */
export function loadScriptProviderSyncV1<Provider extends object>(token: ScriptProviderTokenV1<Provider>, environment: Readonly<Record<string, string | undefined>> = process.env, root: string = SCRIPT_PROVIDER_ROOT_V1): Provider {
  const designated = readScriptProviderMapV1(environment).providers[token.name];
  if (designated === undefined) throw Error(`Script provider ${token.name} is not designated`);
  const path = providerPath(token.name, designated, root);
  const key = token.name + "\0" + path, ready = loaded.get(key);
  if (ready) return ready as Provider;
  const provider = admitProvider(token, requireModule(path) as Readonly<Record<string, unknown>>);
  loaded.set(key, provider);
  return provider;
}
