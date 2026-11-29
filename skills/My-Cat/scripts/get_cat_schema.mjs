#!/usr/bin/env node
import http from 'node:http';

const DEFAULT_URL = 'http://127.0.0.1:27420/mcp';

function parseArgs(argv) {
  let url = DEFAULT_URL;
  for (let i = 0; i < argv.length; i += 1) {
    if (argv[i] === '--url') url = argv[++i] || DEFAULT_URL;
  }
  return { url };
}

function rpc(url, method, params) {
  return new Promise((resolve, reject) => {
    let target;
    try {
      target = new URL(url);
    } catch (error) {
      reject(new Error(`MCP URL 无效：${error.message}`));
      return;
    }
    const body = JSON.stringify({ jsonrpc: '2.0', id: Date.now(), method, params });
    const req = http.request({
      hostname: target.hostname,
      port: target.port || 80,
      path: `${target.pathname}${target.search}`,
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        'Content-Length': Buffer.byteLength(body),
        Accept: 'application/json, text/event-stream'
      }
    }, (res) => {
      let raw = '';
      res.setEncoding('utf8');
      res.on('data', (chunk) => { raw += chunk; });
      res.on('end', () => {
        if (res.statusCode < 200 || res.statusCode >= 300) {
          reject(new Error(`MCP HTTP ${res.statusCode}: ${raw.slice(0, 300)}`));
          return;
        }
        try {
          resolve(JSON.parse(raw));
        } catch (error) {
          reject(new Error(`MCP 返回不是 JSON：${raw.slice(0, 300)}`));
        }
      });
    });
    req.on('error', reject);
    req.write(body);
    req.end();
  });
}

function readResultText(response) {
  if (response?.error) throw new Error(`JSON-RPC error ${response.error.code}: ${response.error.message}`);
  const content = response?.result?.content;
  if (Array.isArray(content)) {
    return content.map((item) => item?.text || '').filter(Boolean).join('\n');
  }
  return JSON.stringify(response?.result ?? {}, null, 2);
}

async function main() {
  const args = parseArgs(process.argv.slice(2));
  const response = await rpc(args.url, 'tools/call', {
    name: 'get_cat_schema',
    arguments: {}
  });
  console.log(readResultText(response));
}

main().catch((error) => {
  console.error(`[get_cat_schema] ${error.message}`);
  process.exit(1);
});
