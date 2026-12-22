import { useQuery } from '@tanstack/react-query';
import { RefreshIcon } from '@/icons';
import { api, errorMessage } from '@/lib/api';
import { t } from '@/lib/i18n';

export function Apps({ onClone }: { onClone: (recipeId: string) => void }) {
  const apps = useQuery({ queryKey: ['apps'], queryFn: api.apps });
  return (
    <>
      <header className="header">
        <h1>{t('nav.apps')}</h1>
        <button type="button" className="btn" onClick={() => void apps.refetch()}>
          <RefreshIcon className="icon" aria-hidden="true" />
          {t('apps.rescan')}
        </button>
      </header>
      {apps.isPending && <p className="muted">{t('common.loading')}</p>}
      {apps.isError && (
        <p className="error" role="alert">
          {errorMessage(apps.error)}
        </p>
      )}
      <ul className="cards">
        {apps.data?.map((a) => (
          <li key={a.recipeId} className="card">
            <strong>{a.name}</strong>
            <span className="muted">
              {t(a.installed ? 'apps.installed' : 'apps.missing')} ·{' '}
              {t(`apps.support.${a.support}`)}
            </span>
            {a.unsupportedReason && <span className="error">{a.unsupportedReason}</span>}
            {a.notes && <span className="muted">{a.notes}</span>}
            <button
              type="button"
              className="btn"
              disabled={!a.installed || a.support === 'unsupported'}
              onClick={() => onClone(a.recipeId)}
            >
              {t('apps.clone')}
            </button>
          </li>
        ))}
      </ul>
    </>
  );
}
