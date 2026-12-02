@@meta when=db&tests@@
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { eq } from 'drizzle-orm';
import { closeDb, getDrizzle } from '@database/drizzle';
import { note } from '@database/schemas';
import { prepareTestDb } from './helpers/db';

const ready = await prepareTestDb();

describe.skipIf(!ready)('base de données (@@dialect@@)', () => {
  beforeAll(() => {
    expect(ready).toBe(true);
  });
  afterAll(async () => {
    await closeDb();
  });

  it('insère puis relit une note', async () => {
    const db = getDrizzle();
    // insert().returning() n'existe pas sur le dialecte MySQL officiel de Drizzle.
    const title = `Bonjour-${Date.now()}`;
    await db.insert(note).values({ title, body: 'Premier test' });
    const rows = await db.select().from(note).where(eq(note.title, title));
    expect(rows).toHaveLength(1);
    expect(rows[0]?.id).toBeTruthy();
    expect(rows[0]?.title).toBe(title);
    expect(rows[0]?.createdAt).toBeInstanceOf(Date);
  });
});
