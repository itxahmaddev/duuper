import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useState, type FormEvent } from 'react';
import type { ProfileView } from '@/bindings/ProfileView';
import { api, errorMessage } from '@/lib/api';
import { t } from '@/lib/i18n';
import { Badge } from './Badge';
import { Dialog } from './Dialog';

const COLORS = ['#6aa8ff', '#5fd07a', '#ffb454', '#ff7a7a', '#c792ea', '#4dd0c8'];

/** Creates a clone, or edits one when `profile` is given. */
export function CloneDialog({
  profile,
  appId,
  onClose,
}: {
  profile?: ProfileView;
  appId?: string;
  onClose: () => void;
}) {
  const client = useQueryClient();
  const apps = useQuery({ queryKey: ['apps'], queryFn: api.apps });
  const usable = (apps.data ?? []).filter((a) => a.installed && a.support !== 'unsupported');
  const [chosen, setChosen] = useState(appId);
  const [name, setName] = useState(profile?.name ?? '');
  const [color, setColor] = useState(profile?.color ?? COLORS[0]!);
  const recipeId = chosen ?? usable[0]?.recipeId;

  const save = useMutation({
    mutationFn: async () => {
      if (profile) await api.update(profile.id, name, color);
      else if (recipeId) await api.create(recipeId, name, color);
    },
    onSuccess: async () => {
      await client.invalidateQueries({ queryKey: ['profiles'] });
      onClose();
    },
  });

  const submit = (e: FormEvent) => {
    e.preventDefault();
    save.mutate();
  };

  return (
    <Dialog title={t(profile ? 'dialog.edit.title' : 'dialog.new.title')} onClose={onClose}>
      <form onSubmit={submit}>
        {!profile && (
          <label className="field">
            {t('dialog.new.app')}
            <select value={recipeId ?? ''} onChange={(e) => setChosen(e.target.value)}>
              {usable.map((a) => (
                <option key={a.recipeId} value={a.recipeId}>
                  {a.name}
                </option>
              ))}
            </select>
          </label>
        )}
        {!profile && apps.isSuccess && usable.length === 0 && (
          <p className="error">{t('dialog.new.noApps')}</p>
        )}
        <label className="field">
          {t('dialog.new.name')}
          <input
            type="text"
            maxLength={40}
            value={name}
            placeholder={t('dialog.new.placeholder')}
            onChange={(e) => setName(e.target.value)}
          />
        </label>
        <fieldset className="field">
          <legend>{t('dialog.new.color')}</legend>
          <div className="swatches">
            {COLORS.map((c) => (
              <label key={c} className="swatch">
                <input
                  type="radio"
                  name="color"
                  checked={color === c}
                  onChange={() => setColor(c)}
                />
                <Badge color={c} />
                <span className="path">{c}</span>
              </label>
            ))}
          </div>
        </fieldset>
        {save.isError && (
          <p className="error" role="alert">
            {errorMessage(save.error)}
          </p>
        )}
        <div className="footer">
          <button type="button" className="btn" onClick={onClose}>
            {t('common.cancel')}
          </button>
          <button
            type="submit"
            className="btn primary"
            disabled={save.isPending || (!profile && !recipeId)}
          >
            {t(profile ? 'common.save' : 'dialog.new.create')}
          </button>
        </div>
      </form>
    </Dialog>
  );
}
