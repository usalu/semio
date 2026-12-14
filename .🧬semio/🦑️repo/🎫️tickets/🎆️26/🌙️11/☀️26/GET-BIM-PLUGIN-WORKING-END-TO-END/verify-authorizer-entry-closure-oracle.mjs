import {deepStrictEqual} from "node:assert";
import {createRequire} from "node:module";
import {readFileSync as read} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";

const scope = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers";
const sites = await import(pathToFileURL(resolve(scope, "🧭️sites/🟦️.ts")).href);
const ts = createRequire(resolve("package.json"))("typescript");
const fixture = JSON.parse(read(resolve(import.meta.dir, "authorizer-entry-closure.vectors.json"), "utf8"));

function parse(input) {
    return ts.createSourceFile("fixture.ts", input, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
}

function entries(source) {
    const result = [];
    function visit(node) {
        if (ts.isNewExpression(node) && node.expression.getText() === "URL"
            && node.arguments?.length >= 2 && node.arguments[1].getText() === "import.meta.url") {
            result.push(ts.isStringLiteral(node.arguments[0]) ? node.arguments[0].text : null);
        }
        ts.forEachChild(node, visit);
    }
    visit(parse(source));
    return result;
}

function roles(source) {
    const result = [];
    for (const statement of parse(source).statements) {
        if (!ts.isVariableStatement(statement) || !statement.modifiers?.some(({kind}) => kind === ts.SyntaxKind.ExportKeyword)) continue;
        for (const decl of statement.declarationList.declarations) {
            if (ts.isIdentifier(decl.name) && decl.name.text.endsWith("_ROLE_V1")
                && decl.initializer && ts.isStringLiteral(decl.initializer) && decl.initializer.text.startsWith("--semio-role=")) {
                result.push({name: decl.name.text, role: decl.initializer.text});
            }
        }
    }
    return result;
}

function dispatcher(source) {
    const names = new Set();
    function visit(node) {
        if (ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.EqualsEqualsEqualsToken
            && ts.isElementAccessExpression(node.left) && node.left.expression.getText() === "args"
            && ts.isNumericLiteral(node.left.argumentExpression) && node.left.argumentExpression.text === "0"
            && ts.isIdentifier(node.right) && node.right.text.endsWith("_ROLE_V1")) {
            names.add(node.right.text);
        }
        ts.forEachChild(node, visit);
    }
    visit(parse(source));
    return [...names];
}

for (const row of fixture.entries) {
    deepStrictEqual(entries(row.source), row.expected);
    deepStrictEqual(sites.closureEntrySitesV1(row.path, row.source).map(site => site.specifier), row.expected);
}
for (const row of fixture.workers) {
    deepStrictEqual(roles(row.source), row.expected);
    deepStrictEqual(sites.closureWorkerRolesV1(row.source), row.expected);
}
for (const row of fixture.dispatchers) {
    deepStrictEqual(dispatcher(row.source), row.expected);
    deepStrictEqual([...sites.closureDispatchedRoleNamesV1(row.source)], row.expected);
}
console.log(JSON.stringify({parser: ts.version, entries: fixture.entries.length, workers: fixture.workers.length, dispatchers: fixture.dispatchers.length}));
