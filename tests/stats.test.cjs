const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

function page() {
    const html = fs.readFileSync(path.join(__dirname, '../stats.html'), 'utf8');
    const script = html.match(/<script>\s*([\s\S]*?)<\/script>/)[1];
    const elements = new Map();
    const callbacks = {};
    const pending = [];
    function element(id) {
        if (!elements.has(id)) elements.set(id, {
            value: '', style: {}, textContent: '',
            addEventListener: (event, fn) => callbacks[`${id}:${event}`] = fn,
        });
        return elements.get(id);
    }
    const context = vm.createContext({
        t: s => s, URLSearchParams,
        document: { getElementById: element, addEventListener: (event, fn) => callbacks[event] = fn },
        window: { location: { search: '' } },
        fetch: () => new Promise((resolve, reject) => pending.push({ resolve, reject })),
    });
    vm.runInContext(script, context);
    vm.runInContext(`
        loadServerStatus = () => {};
        loadAllLeaderboards = () => {};
        showPlayer = p => { window.result = p.name; };
        showError = title => { window.result = title; };
    `, context);
    callbacks.DOMContentLoaded();
    return {
        context, pending,
        search(name) {
            element('player-search').value = name;
            return callbacks['search-form:submit']({ preventDefault() {} });
        },
    };
}

const response = name => ({ ok: true, json: async () => ({ success: true, data: { name } }) });

test('a late success or failure cannot replace the newest search', async () => {
    for (const fail of [false, true]) {
        const p = page();
        const first = p.search('FirstPlayer');
        const second = p.search('SecondPlayer');
        p.pending[1].resolve(response('SecondPlayer'));
        await second;
        if (fail) p.pending[0].reject(new Error('network error'));
        else p.pending[0].resolve(response('FirstPlayer'));
        await first;
        assert.equal(p.context.window.result, 'SecondPlayer');
    }
});

test('returning to leaderboards discards a pending search', async () => {
    const p = page();
    const search = p.search('FirstPlayer');
    p.context.showLeaderboard();
    p.pending[0].resolve(response('FirstPlayer'));
    await search;
    assert.equal(p.context.window.result, undefined);
});

test('server errors are not presented as missing players', async () => {
    const p = page();
    const search = p.search('FirstPlayer');
    p.pending[0].resolve({ ok: false, status: 500 });
    await search;
    assert.equal(p.context.window.result, 'Connection Error');
});

test('avatar fallback exists and cannot retry itself', () => {
    const p = page();
    const image = {};
    p.context.setSkin(image, 'https://example.invalid/avatar.png');
    image.onerror();
    assert.equal(image.onerror, null);
    assert.ok(fs.existsSync(path.join(__dirname, '..', image.src)));
});
