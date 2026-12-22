import { useMutation, useQueryClient } from '@tanstack/react-query';
import { api } from '@/lib/api';
import { t } from '@/lib/i18n';
import { Dialog } from './Dialog';

export function TosDialog({ onClose }: { onClose: () => void }) {
  const client = useQueryClient();
  const accept = useMutation({
    mutationFn: api.acknowledgeTos,
    onSuccess: (config) => client.setQueryData(['settings'], config),
  });
  return (
    <Dialog title={t('tos.title')} onClose={onClose}>
      <p>{t('tos.body')}</p>
      <div className="footer">
        <button type="button" className="btn" onClick={onClose}>
          {t('common.cancel')}
        </button>
        <button type="button" className="btn primary" onClick={() => accept.mutate()}>
          {t('tos.accept')}
        </button>
      </div>
    </Dialog>
  );
}
