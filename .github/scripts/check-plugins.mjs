// Checks the plugins in this repository: every JSON file parses, every plugin the
// Claude Code marketplace lists exists, and the prompt-recall hook calls the hosted
// `recall` tool with the prompt and the session id. No dependencies.
import { readFileSync, readdirSync, statSync, existsSync } from 'node:fs';
import { join } from 'node:path';

const errors = [];
const fail = (msg) => errors.push(msg);

function jsonFiles(dir) {
  const out = [];
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) out.push(...jsonFiles(p));
    else if (name.endsWith('.json')) out.push(p);
  }
  return out;
}

const parsed = new Map();
for (const file of [...jsonFiles('.claude-plugin'), ...jsonFiles('plugins')]) {
  try {
    parsed.set(file, JSON.parse(readFileSync(file, 'utf8')));
  } catch (e) {
    fail(`${file}: does not parse: ${e.message}`);
  }
}

const marketplace = parsed.get(join('.claude-plugin', 'marketplace.json'));
if (!marketplace) fail('.claude-plugin/marketplace.json is missing');
for (const p of marketplace?.plugins ?? []) {
  const manifest = join(p.source, '.claude-plugin', 'plugin.json');
  if (!existsSync(manifest)) fail(`marketplace lists ${p.name} at ${p.source}, but ${manifest} is missing`);
  else if (parsed.get(manifest)?.name !== p.name) fail(`${manifest}: name is not "${p.name}"`);
}

const cc = join('plugins', 'context-vault');
const servers = parsed.get(join(cc, '.mcp.json'))?.mcpServers ?? {};
if (!servers['context-vault']?.url) fail(`${cc}/.mcp.json: no "context-vault" server with a url`);

const hooks = parsed.get(join(cc, 'hooks', 'hooks.json'))?.hooks?.UserPromptSubmit ?? [];
const recall = hooks.flatMap((h) => h.hooks ?? []).find((h) => h.type === 'mcp_tool' && h.tool === 'recall');
if (!recall) {
  fail(`${cc}/hooks/hooks.json: no UserPromptSubmit mcp_tool hook that calls "recall"`);
} else {
  if (recall.server !== 'plugin:context-vault:context-vault') fail(`recall hook: server is "${recall.server}", not "plugin:context-vault:context-vault"`);
  if (recall.input?.prompt !== '${prompt}') fail('recall hook: input.prompt is not "${prompt}"');
  if (recall.input?.session_id !== '${session_id}') fail('recall hook: input.session_id is not "${session_id}"');
}

const openai = join('plugins', 'context-vault-openai');
if (!parsed.get(join(openai, 'mcp.json'))?.mcpServers?.['context-vault']?.url) fail(`${openai}/mcp.json: no "context-vault" server with a url`);
if (!parsed.get(join(openai, 'plugin.json'))?.name) fail(`${openai}/plugin.json: no name`);

if (errors.length) {
  for (const e of errors) console.error(`✗ ${e}`);
  process.exit(1);
}
console.log(`✓ ${parsed.size} JSON files parse; marketplace, MCP servers and the recall hook check out`);
