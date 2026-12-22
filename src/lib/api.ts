import { invoke } from '@tauri-apps/api/core';
import type { AppError } from '@/bindings/AppError';
import type { AppView } from '@/bindings/AppView';
import type { Config } from '@/bindings/Config';
import type { ProfileView } from '@/bindings/ProfileView';

export const api = {
  version: () => invoke<string>('app_get_version'),
  apps: () => invoke<AppView[]>('apps_list'),
  profiles: () => invoke<ProfileView[]>('profiles_list'),
  create: (recipeId: string, name: string, color: string) =>
    invoke<ProfileView>('profiles_create', { recipeId, name, color }),
  update: (id: string, name: string, color: string) =>
    invoke<void>('profiles_update', { id, name, color }),
  launch: (id: string) => invoke<number | null>('profiles_launch', { id }),
  stop: (id: string, force: boolean) => invoke<void>('profiles_stop', { id, force }),
  remove: (id: string) => invoke<void>('profiles_delete', { id }),
  size: (id: string) => invoke<number>('profiles_size', { id }),
  openFolder: (id: string) => invoke<void>('profiles_open_folder', { id }),
  settings: () => invoke<Config>('settings_get'),
  acknowledgeTos: () => invoke<Config>('settings_acknowledge_tos'),
};

const isAppError = (e: unknown): e is AppError =>
  typeof e === 'object' && e !== null && 'code' in e && 'message' in e;

export const errorMessage = (e: unknown): string => (isAppError(e) ? e.message : String(e));
