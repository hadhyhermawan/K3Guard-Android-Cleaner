import test from 'node:test';
import assert from 'node:assert/strict';
import { median, mib, advice, desc, label } from '../src/data.ts';

test('median RAM tetap akurat untuk sampel ganjil, genap dan kosong', () => {
  const data = [120, 10, 40, 80, 30];
  assert.equal(median(data), 40);
  assert.deepEqual(data, [120, 10, 40, 80, 30]);
  assert.equal(median([2, 8, 3, 90]), 5.5);
  assert.equal(median([]), null);
});
test('data PSS tak terukur dibedakan dari nilai 0', () => {
  assert.equal(mib(null), '—');
  assert.equal(mib(0), '0,0 MiB');
  assert.equal(mib(1536), '1,5 MiB');
});
test('status sistem dan peran utama lebih diutamakan daripada tinjauan', () => {
  const app = { id: 'org.example.test', focus: true, protected: true };
  assert.equal(label(app), app.id);
  assert.equal(advice(app), 'Dilindungi');
  assert.equal(advice({ ...app, role: 'SMS utama' }), 'SMS utama');
  assert.equal(advice({ ...app, disabled: true }), 'Nonaktif');
  assert.match(desc({ ...app, shared: true }), /UID/);
});
