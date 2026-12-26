// 🧾️ Validation against the published MCP schema with whatever validator this machine has: ajv, else the repository's own JSON Schema subset validator (no dependencies), else none, which the harness reports as "not run".
import {join} from 'node:path'
import {pathToFileURL} from 'node:url'
import {repoRoot} from './mcp-client.mjs'

const own = join(repoRoot, '🧰️framework/🔨️modules/🧬️schema/✅️validator/🟦️.ts')

/** ✅️ `{validator, check}`: `check(definition, value)` answers the errors as one text, or undefined when the value fits; `validator` is null and `check` absent when neither validator loads. */
export async function publishedSchema(schema) {
  try {
    const {default: Ajv} = await import('ajv')
    const ajv = new Ajv({strict: false, validateFormats: false}).addSchema(schema)
    const compiled = new Map()
    return {validator: 'ajv', check: (definition, value) => {
      if (!compiled.has(definition)) compiled.set(definition, ajv.compile({$ref: `${schema.$id}#/$defs/${definition}`}))
      const validate = compiled.get(definition)
      return validate(value) ? undefined : ajv.errorsText(validate.errors)
    }}
  } catch (error) { if (error.code !== 'ERR_MODULE_NOT_FOUND') throw error }
  try {
    const {compileJsonSchemaSubset} = await import(pathToFileURL(own))
    const compiled = new Map()
    return {validator: 'repository subset validator', check: (definition, value) => {
      if (!compiled.has(definition)) compiled.set(definition, compileJsonSchemaSubset(schema.$defs[definition], schema))
      const errors = compiled.get(definition).validate(JSON.parse(JSON.stringify(value)))
      return errors.length ? errors.join('; ') : undefined
    }}
  } catch (error) {
    console.log(`no JSON Schema validator: ${error.message.split('\n')[0]}`)
    return {validator: null}
  }
}
