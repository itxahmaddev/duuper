import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import type { ProfileView } from '@/bindings/ProfileView';
import { Badge } from '@/components/Badge';
import { CloneDialog } from '@/components/CloneDialog';
import { DeleteDialog } from '@/components/DeleteDialog';
import { AddIcon, EditIcon, FolderIcon, PlayIcon, StopIcon, TrashIcon } from '@/icons';
import { api, errorMessage } from '@/lib/api';
import { t, type Key } from '@/lib/i18n';

type Open = { kind: 'edit' | 'delete'; id: string } | null;

export function Clones({ onNew, onChooseApp }: { onNew: () => void; onChooseApp: () => void }) {
  const client = useQueryClient();
  const profiles = useQuery({
    queryKey: ['profiles'],
    queryFn: api.profiles,
    refetchInterval: 2000,
  });
  const [open, setOpen] = useState<Open>(null);
  // Clones whose graceful stop was requested a while ago and may need force.
  const [stubborn, setStubborn] = useState<ReadonlySet<string>>(new Set());

  const action = useMutation({
    mutationFn: (run: () => Promise<unknown>) => run(),
    onSettled: () => client.invalidateQueries({ queryKey: ['profiles'] }),
  });

  const stop = (p: ProfileView) => {
    const force = stubborn.has(p.id);
    action.mutate(() => api.stop(p.id, force));
    if (!force) setTimeout(() => setStubborn((s) => new Set(s).add(p.id)), 3000);
  };
  const launch = (p: ProfileView) => {
    setStubborn((s) => new Set([...s].filter((id) => id !== p.id)));
    action.mutate(() => api.launch(p.id));
  };

  const list = profiles.data ?? [];
  const selected = list.find((p) => p.id === open?.id);
  const label = (key: Key, p: ProfileView) => t('clones.action', { action: t(key), name: p.name });

  return (
    <>
      <header className="header">
        <div>
          <h1>{t('nav.clones')}</h1>
          <span className="muted">
            {t('clones.summary', {
              total: list.length,
              running: list.filter((p) => p.running).length,
            })}
          </span>
        </div>
        <button type="button" className="btn primary" onClick={onNew}>
          <AddIcon className="icon" aria-hidden="true" />
          {t('clones.new')}
        </button>
      </header>

      {profiles.isPending && <p className="muted">{t('common.loading')}</p>}
      {(profiles.isError || action.isError) && (
        <p className="error" role="alert">
          {errorMessage(profiles.error ?? action.error)}
        </p>
      )}
      {profiles.isSuccess && list.length === 0 && (
        <div>
          <p>{t('clones.empty.title')}</p>
          <button type="button" className="btn" onClick={onChooseApp}>
            {t('clones.empty.action')}
          </button>
        </div>
      )}

      {list.length > 0 && (
        <table className="list">
          <thead>
            <tr>
              <th>{t('clones.col.clone')}</th>
              <th>{t('clones.col.folder')}</th>
              <th>{t('clones.col.status')}</th>
              <th>{t('clones.col.actions')}</th>
            </tr>
          </thead>
          <tbody>
            {list.map((p) => (
              <tr key={p.id}>
                <td>
                  <Badge color={p.color} />
                  <strong>{p.name}</strong> <span className="muted">· {p.appName}</span>
                </td>
                <td className="path">{p.dataDir}</td>
                <td className={p.running ? 'running' : 'muted'}>
                  {t(p.running ? 'clones.running' : 'clones.stopped')}
                </td>
                <td>
                  <div className="actions">
                    {p.running ? (
                      <button type="button" className="btn" onClick={() => stop(p)}>
                        <StopIcon className="icon" aria-hidden="true" />
                        {t(stubborn.has(p.id) ? 'clones.forceStop' : 'clones.stop')}
                      </button>
                    ) : (
                      <button type="button" className="btn" onClick={() => launch(p)}>
                        <PlayIcon className="icon" aria-hidden="true" />
                        {t('clones.launch')}
                      </button>
                    )}
                    <button
                      type="button"
                      className="btn"
                      aria-label={label('clones.edit', p)}
                      title={t('clones.edit')}
                      onClick={() => setOpen({ kind: 'edit', id: p.id })}
                    >
                      <EditIcon className="icon" aria-hidden="true" />
                    </button>
                    <button
                      type="button"
                      className="btn"
                      aria-label={label('clones.openFolder', p)}
                      title={t('clones.openFolder')}
                      onClick={() => action.mutate(() => api.openFolder(p.id))}
                    >
                      <FolderIcon className="icon" aria-hidden="true" />
                    </button>
                    <button
                      type="button"
                      className="btn danger"
                      aria-label={label('clones.delete', p)}
                      title={t('clones.delete')}
                      onClick={() => setOpen({ kind: 'delete', id: p.id })}
                    >
                      <TrashIcon className="icon" aria-hidden="true" />
                    </button>
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}

      {open?.kind === 'edit' && selected && (
        <CloneDialog profile={selected} onClose={() => setOpen(null)} />
      )}
      {open?.kind === 'delete' && selected && (
        <DeleteDialog profile={selected} onClose={() => setOpen(null)} />
      )}
    </>
  );
}
