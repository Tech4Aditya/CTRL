-- Supabase/Postgres schema foundation. Not a deployed service.
create table if not exists public.profiles (
  id uuid primary key references auth.users(id) on delete cascade,
  display_name text not null check (char_length(display_name) between 1 and 32),
  avatar_url text,
  created_at timestamptz not null default now()
);
create table if not exists public.season_scores (
  season_id text not null,
  user_id uuid not null references auth.users(id) on delete cascade,
  xp bigint not null default 0 check (xp >= 0),
  rating integer not null default 1000 check (rating between 0 and 100000),
  updated_at timestamptz not null default now(),
  primary key (season_id,user_id)
);
alter table public.profiles enable row level security;
alter table public.season_scores enable row level security;
create policy "profiles readable" on public.profiles for select using (true);
create policy "profile owner writes" on public.profiles for insert with check (auth.uid() = id);
create policy "profile owner updates" on public.profiles for update using (auth.uid() = id) with check (auth.uid() = id);
create policy "scores readable" on public.season_scores for select using (true);
-- Score writes should be performed by a trusted server function after validating signed task events.
