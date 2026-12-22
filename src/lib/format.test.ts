import { describe, expect, it } from 'vitest';
import { formatBytes } from './format';
import { t } from './i18n';

describe('formatBytes', () => {
  it('picks a readable unit', () => {
    expect(formatBytes(0)).toBe('0 B');
    expect(formatBytes(1536)).toBe('1.5 KB');
    expect(formatBytes(5 * 1024 ** 3)).toBe('5.0 GB');
  });
});

describe('t', () => {
  it('fills placeholders', () => {
    expect(t('clones.summary', { total: 2, running: 1 })).toBe('Clones: 2 · Running: 1');
  });
});
