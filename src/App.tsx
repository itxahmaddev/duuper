import { useQuery } from '@tanstack/react-query';
import { useEffect, useState } from 'react';
import { CloneDialog } from '@/components/CloneDialog';
import { TosDialog } from '@/components/TosDialog';
import { AppsIcon, ClonesIcon, InfoIcon } from '@/icons';
import { api } from '@/lib/api';
import { t } from '@/lib/i18n';
import { About } from '@/pages/About';
import { Apps } from '@/pages/Apps';
import { Clones } from '@/pages/Clones';

const PAGES = [
  { id: 'clones', label: 'nav.clones', Icon: ClonesIcon },
  { id: 'apps', label: 'nav.apps', Icon: AppsIcon },
  { id: 'about', label: 'nav.about', Icon: InfoIcon },
] as const;

export function App() {
  const [page, setPage] = useState<(typeof PAGES)[number]['id']>('clones');
  const [creating, setCreating] = useState<{ appId?: string } | null>(null);
  const settings = useQuery({ queryKey: ['settings'], queryFn: api.settings });

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'n') {
        e.preventDefault();
        setCreating({});
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  return (
    <div className="layout">
      <nav className="sidebar">
        {PAGES.map(({ id, label, Icon }) => (
          <button
            key={id}
            type="button"
            className="btn nav"
            aria-current={page === id ? 'page' : undefined}
            onClick={() => setPage(id)}
          >
            <Icon className="icon" aria-hidden="true" />
            {t(label)}
          </button>
        ))}
      </nav>
      <main className="content">
        {page === 'clones' && (
          <Clones onNew={() => setCreating({})} onChooseApp={() => setPage('apps')} />
        )}
        {page === 'apps' && <Apps onClone={(appId) => setCreating({ appId })} />}
        {page === 'about' && <About />}
      </main>
      {creating &&
        settings.data &&
        (settings.data.tosAcknowledged ? (
          <CloneDialog appId={creating.appId} onClose={() => setCreating(null)} />
        ) : (
          <TosDialog onClose={() => setCreating(null)} />
        ))}
    </div>
  );
}
