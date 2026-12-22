import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { ProfileView } from '@/bindings/ProfileView';
import { api, errorMessage } from '@/lib/api';
import { formatBytes } from '@/lib/format';
import { t } from '@/lib/i18n';
import { Dialog } from './Dialog';

export function DeleteDialog({ profile, onClose }: { profile: ProfileView; onClose: () => void }) {
  const client = useQueryClient();
  const size = useQuery({ queryKey: ['size', profile.id], queryFn: () => api.size(profile.id) });
  const remove = useMutation({
    mutationFn: () => api.remove(profile.id),
    onSuccess: async () => {
      await client.invalidateQueries({ queryKey: ['profiles'] });
      onClose();
    },
  });
  return (
    <Dialog title={t('dialog.delete.title', { name: profile.name })} onClose={onClose}>
      <p className="path">{profile.dataDir}</p>
      <p>
        {t('dialog.delete.size', {
          size: size.data === undefined ? t('common.loading') : formatBytes(size.data),
        })}
      </p>
      <p>{t('dialog.delete.body')}</p>
      {profile.running && <p className="error">{t('dialog.delete.running')}</p>}
      {remove.isError && (
        <p className="error" role="alert">
          {errorMessage(remove.error)}
        </p>
      )}
      <div className="footer">
        <button type="button" className="btn" onClick={onClose}>
          {t('common.cancel')}
        </button>
        <button
          type="button"
          className="btn danger"
          disabled={profile.running || remove.isPending}
          onClick={() => remove.mutate()}
        >
          {t('clones.delete')}
        </button>
      </div>
    </Dialog>
  );
}
