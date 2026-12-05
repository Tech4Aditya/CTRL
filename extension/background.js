const MAX_RULES = 400;
const NATIVE_HOST = 'com.caldrith.ctrl';
let nativePort;

function normaliseDomain(value) {
  return String(value || '').trim().toLowerCase()
    .replace(/^https?:\/\//, '').replace(/^www\./, '').split('/')[0];
}

async function applyRules(input) {
  if (!Array.isArray(input)) throw new Error('Blocklist must be an array.');
  const domains = [...new Set(input.map(normaliseDomain))];
  if (domains.some(d => !/^(?=.{1,253}$)(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z]{2,63}$/.test(d))) {
    throw new Error('Blocklist contains an invalid domain.');
  }
  if (domains.length > MAX_RULES) throw new Error(`Blocklist exceeds ${MAX_RULES} domains.`);
  const existing = await chrome.declarativeNetRequest.getDynamicRules();
  await chrome.declarativeNetRequest.updateDynamicRules({
    removeRuleIds: existing.map(rule => rule.id),
    addRules: domains.map((domain, index) => ({
      id: index + 1, priority: 1, action: { type: 'block' },
      condition: { urlFilter: `||${domain}^`, resourceTypes: ['main_frame'] }
    }))
  });
}

chrome.runtime.onInstalled.addListener(async () => {
  const { blocked = [] } = await chrome.storage.local.get({ blocked: [] });
  await applyRules(blocked);
});
chrome.storage.onChanged.addListener((changes, area) => {
  if (area === 'local' && changes.blocked) applyRules(changes.blocked.newValue || []).catch(console.error);
});

function connectNative() {
  if (nativePort) return;
  try {
    nativePort = chrome.runtime.connectNative(NATIVE_HOST);
    nativePort.onMessage.addListener(message => {
      if (message?.type === 'policy' && Array.isArray(message.blocked_domains)) {
        chrome.storage.local.set({ blocked: message.blocked_domains, bridgeConnected: true });
      } else if (message?.type === 'error') {
        chrome.storage.local.set({ bridgeError: message.message, bridgeConnected: false });
      }
    });
    nativePort.onDisconnect.addListener(() => {
      nativePort = undefined;
      chrome.storage.local.set({ bridgeConnected: false, bridgeError: chrome.runtime.lastError?.message || 'Native host disconnected' });
    });
    nativePort.postMessage({ type: 'get_policy' });
  } catch (error) {
    nativePort = undefined;
    chrome.storage.local.set({ bridgeConnected: false, bridgeError: String(error) });
  }
}

chrome.runtime.onStartup.addListener(connectNative);
chrome.runtime.onInstalled.addListener(connectNative);
chrome.storage.onChanged.addListener((changes, area) => {
  if (area === 'local' && changes.blocked && nativePort) {
    nativePort.postMessage({ type: 'set_policy', blocked_domains: changes.blocked.newValue || [] });
  }
});
