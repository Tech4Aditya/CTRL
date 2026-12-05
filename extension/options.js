const area = document.getElementById('domains');
const status = document.getElementById('status');
const clean = text => {
  const domains = [...new Set(text.split(/[\n,]/).map(x => x.trim().toLowerCase()
    .replace(/^https?:\/\//, '').replace(/^www\./, '').split('/')[0]).filter(Boolean))];
  if (domains.length > 400) throw new Error('A maximum of 400 domains is supported.');
  if (domains.some(x => !/^(?=.{1,253}$)(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z]{2,63}$/.test(x))) {
    throw new Error('Enter valid hostnames such as youtube.com.');
  }
  return domains;
};

chrome.storage.local.get({ blocked: [] }, value => { area.value = value.blocked.join('\n'); });
const bridgeStatus = () => chrome.storage.local.get({ bridgeConnected: false, bridgeError: '' }, value => {
  const note = document.getElementById('bridge');
  note.textContent = value.bridgeConnected ? 'Live sync connected to CTRL.' : value.bridgeError ? `Live sync unavailable: ${value.bridgeError}` : 'Live sync is not connected. Connect from CTRL Focus.';
  note.dataset.connected = value.bridgeConnected ? 'true' : 'false';
});
bridgeStatus();
chrome.storage.onChanged.addListener((changes, areaName) => {
  if (areaName === 'local' && (changes.bridgeConnected || changes.bridgeError)) bridgeStatus();
});
document.getElementById('save').onclick = () => {
  const blocked = clean(area.value);
  chrome.storage.local.set({ blocked }, () => { status.textContent = `Saved ${blocked.length} blocked domains.`; });
};
document.getElementById('import').onclick = () => document.getElementById('file').click();
document.getElementById('file').onchange = async event => {
  const file = event.target.files?.[0]; if (!file) return;
  try {
    const policy = JSON.parse(await file.text());
    if (!Array.isArray(policy.blocked_domains)) throw new Error('Missing blocked_domains array');
    if (policy.blocked_domains.length > 400 || policy.blocked_domains.some(x => typeof x !== 'string')) throw new Error('Policy contains invalid domains.');
    const blocked = clean(policy.blocked_domains.join('\n'));
    area.value = blocked.join('\n');
    chrome.storage.local.set({ blocked }, () => { status.textContent = `Imported ${blocked.length} domains from CTRL policy.`; });
  } catch (error) { status.textContent = `Import failed: ${error.message}`; }
  event.target.value = '';
};
