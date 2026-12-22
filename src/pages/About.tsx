import { useQuery } from '@tanstack/react-query';
import { api } from '@/lib/api';
import { t } from '@/lib/i18n';

export function About() {
  const version = useQuery({ queryKey: ['version'], queryFn: api.version });
  return (
    <>
      <header className="header">
        <h1>{t('nav.about')}</h1>
      </header>
      <p>{t('about.version', { version: version.data ?? '' })}</p>
      <p>{t('about.license')}</p>
      <h2>{t('about.notices')}</h2>
      <p>{t('about.icons')}</p>
    </>
  );
}
