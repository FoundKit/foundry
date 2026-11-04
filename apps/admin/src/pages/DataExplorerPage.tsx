import React, { useState, useEffect } from 'react';
import { useTranslation } from 'react-i18next';
import {
  Plus,
  Trash2,
  Edit2,
  Database,
  Layers,
  AlertTriangle,
  Link as LinkIcon,
  Search,
} from 'lucide-react';
import { Card, Button, Input, Modal, Badge, Pagination } from '../components/UiWidgets';
import { api } from '../services/api';
import { ModelFieldItem, ModelItem, ModelRecordItem, SystemItem } from '../types';

interface DataExplorerProps {
  currentSystem: SystemItem | null;
  queryParams?: Record<string, string>;
  onUpdateParams?: (params: Record<string, any>) => void;
  onNavigate?: (tab: string) => void;
}

export function DataExplorerPage({
  currentSystem,
  queryParams,
  onUpdateParams,
  onNavigate,
}: DataExplorerProps) {
  const { t } = useTranslation();
  const [models, setModels] = useState<ModelItem[]>([]);
  const [selectedModel, setSelectedModel] = useState<ModelItem | null>(null);
  const [fields, setFields] = useState<ModelFieldItem[]>([]);
  const [records, setRecords] = useState<ModelRecordItem[]>([]);
  const [loading, setLoading] = useState(false);
  const [total, setTotal] = useState(0);

  // Cache of target model records for relation fields: { [target_model_slug]: ModelRecordItem[] }
  const [relationRecords, setRelationRecords] = useState<Record<string, ModelRecordItem[]>>({});

  const currentPage = Number(queryParams?.page) || 1;
  const currentPageSize = Number(queryParams?.page_size) || 15;

  // Record Create/Edit Modal
  const [isRecordModalOpen, setIsRecordModalOpen] = useState(false);
  const [editingRecord, setEditingRecord] = useState<ModelRecordItem | null>(null);
  const [formData, setFormData] = useState<Record<string, any>>({});
  const [relationSearchId, setRelationSearchId] = useState<Record<string, string>>({});
  const [relationSearchLoading, setRelationSearchLoading] = useState<Record<string, boolean>>({});
  const [relationSearchMsg, setRelationSearchMsg] = useState<
    Record<string, { type: 'success' | 'error'; text: string } | undefined>
  >({});

  const loadModels = async (slug: string) => {
    try {
      const list = await api.listModels(slug);
      setModels(list);

      const targetModelSlug = queryParams?.model;
      const matched = list.find((m) => m.slug === targetModelSlug);

      if (matched) {
        setSelectedModel(matched);
      } else if (list.length > 0) {
        setSelectedModel(list[0]);
        if (onUpdateParams && !targetModelSlug) {
          onUpdateParams({ model: list[0].slug });
        }
      } else {
        setSelectedModel(null);
      }
    } catch (err) {
      console.error(err);
      setModels([]);
      setSelectedModel(null);
    }
  };

  const loadRelationRecords = async (
    systemSlug: string,
    modelFields: ModelFieldItem[],
    recordsToInspect: ModelRecordItem[] = [],
  ) => {
    const relationFields = modelFields.filter(
      (f) => f.field_type === 'relation' && f.options?.target_model,
    );

    for (const f of relationFields) {
      const tm = f.options.target_model as string;
      const targetSys = (f.options.target_system as string) || systemSlug;
      if (!tm) continue;
      try {
        // Default render recent 10 records as options
        const res = await api.listRecords(targetSys, tm, { page: 1, page_size: 10 });
        const itemsMap = new Map<number, ModelRecordItem>();
        res.items.forEach((item) => itemsMap.set(item.id, item));

        // Also check if any displayed record in the current page references an ID not in the recent 10
        const referencedIds = new Set<number>();
        recordsToInspect.forEach((r) => {
          const val = r.data[f.name];
          if (val !== undefined && val !== null && val !== '') {
            const num = Number(val);
            if (!Number.isNaN(num) && !itemsMap.has(num)) {
              referencedIds.add(num);
            }
          }
        });

        for (const refId of referencedIds) {
          try {
            const singleRec = await api.getRecord(targetSys, tm, refId);
            itemsMap.set(singleRec.id, singleRec);
          } catch {
            // Ignore missing record
          }
        }

        const itemsList = Array.from(itemsMap.values());
        setRelationRecords((prev) => ({
          ...prev,
          [tm]: itemsList,
          [`${targetSys}:${tm}`]: itemsList,
        }));
      } catch (err) {
        console.error(`Failed to prefetch relation records for model ${targetSys}/${tm}:`, err);
      }
    }
  };

  const loadRecords = async (slug: string, model: ModelItem, page: number, pageSize: number) => {
    setLoading(true);
    try {
      const [f, recs] = await Promise.all([
        api.listModelFields(slug, model.id),
        api.listRecords(slug, model.slug, { page, page_size: pageSize }),
      ]);
      setFields(f);
      setRecords(recs.items);
      setTotal(recs.pagination.total);

      // Pre-load recent 10 relation records + referenced page records for display
      loadRelationRecords(slug, f, recs.items);
    } catch (err) {
      console.error(err);
      setFields([]);
      setRecords([]);
      setTotal(0);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    if (currentSystem?.slug) {
      loadModels(currentSystem.slug);
    } else {
      setModels([]);
      setSelectedModel(null);
      setFields([]);
      setRecords([]);
      setTotal(0);
    }
  }, [currentSystem?.slug]);

  // If queryParams.model changes externally
  useEffect(() => {
    if (queryParams?.model && models.length > 0) {
      const found = models.find((m) => m.slug === queryParams.model);
      if (found && found.id !== selectedModel?.id) {
        setSelectedModel(found);
      }
    }
  }, [queryParams?.model, models]);

  useEffect(() => {
    if (currentSystem?.slug && selectedModel) {
      loadRecords(currentSystem.slug, selectedModel, currentPage, currentPageSize);
    } else {
      setFields([]);
      setRecords([]);
      setTotal(0);
    }
  }, [currentSystem?.slug, selectedModel, currentPage, currentPageSize]);

  const handleSelectModel = (modelSlug: string) => {
    const m = models.find((x) => x.slug === modelSlug);
    if (m) {
      setSelectedModel(m);
      if (onUpdateParams) {
        onUpdateParams({ model: m.slug, page: 1 });
      }
    }
  };

  const handlePageChange = (page: number) => {
    if (onUpdateParams) {
      onUpdateParams({ page });
    }
  };

  const handlePageSizeChange = (page_size: number) => {
    if (onUpdateParams) {
      onUpdateParams({ page: 1, page_size });
    }
  };

  const openCreateModal = () => {
    setEditingRecord(null);
    setRelationSearchId({});
    setRelationSearchMsg({});
    const initial: Record<string, any> = {
      sort: 255,
    };
    fields.forEach((f) => {
      initial[f.name] =
        f.default_value !== undefined ? f.default_value : f.field_type === 'boolean' ? false : '';
    });
    setFormData(initial);
    setIsRecordModalOpen(true);
  };

  const openEditModal = (rec: ModelRecordItem) => {
    setEditingRecord(rec);
    setRelationSearchId({});
    setRelationSearchMsg({});
    // Initialize formData strictly using current active schema fields.
    // Any obsolete/deleted fields present in rec.data are intentionally omitted so they are purged upon save.
    const initial: Record<string, any> = {
      sort: rec.sort !== undefined ? rec.sort : 255,
    };
    fields.forEach((f) => {
      initial[f.name] =
        rec.data[f.name] !== undefined
          ? rec.data[f.name]
          : f.default_value !== undefined
            ? f.default_value
            : f.field_type === 'boolean'
              ? false
              : '';

      // If record references a relation ID not present in current relation cache, fetch it
      if (f.field_type === 'relation' && f.options?.target_model && currentSystem?.slug) {
        const val = rec.data[f.name];
        if (val !== undefined && val !== null && val !== '') {
          const num = Number(val);
          const targetSys = (f.options.target_system as string) || currentSystem.slug;
          const cached = relationRecords[f.options.target_model] || [];
          if (!Number.isNaN(num) && !cached.some((r) => r.id === num)) {
            api
              .getRecord(targetSys, f.options.target_model, num)
              .then((singleRec) => {
                setRelationRecords((prev) => ({
                  ...prev,
                  [f.options.target_model]: [singleRec, ...(prev[f.options.target_model] || [])],
                  [`${targetSys}:${f.options.target_model}`]: [
                    singleRec,
                    ...(prev[`${targetSys}:${f.options.target_model}`] || []),
                  ],
                }));
              })
              .catch(() => {});
          }
        }
      }
    });
    setFormData(initial);
    setIsRecordModalOpen(true);
  };

  const handleSearchRelationRecord = async (
    fieldName: string,
    targetModel: string,
    targetSystem?: string,
  ) => {
    const sys = targetSystem || currentSystem?.slug;
    if (!sys) return;
    const rawId = (relationSearchId[fieldName] || '').trim();
    if (!rawId) return;
    const numId = Number(rawId);
    if (Number.isNaN(numId)) {
      setRelationSearchMsg((prev) => ({
        ...prev,
        [fieldName]: { type: 'error', text: t('explorer.invalid_id') || '请输入有效的记录 ID' },
      }));
      return;
    }

    setRelationSearchLoading((prev) => ({ ...prev, [fieldName]: true }));
    setRelationSearchMsg((prev) => ({ ...prev, [fieldName]: undefined }));

    try {
      const rec = await api.getRecord(sys, targetModel, numId);
      // Add to relationRecords if not already present
      setRelationRecords((prev) => {
        const existing = prev[targetModel] || [];
        if (!existing.some((r) => r.id === rec.id)) {
          return {
            ...prev,
            [targetModel]: [rec, ...existing],
            [`${sys}:${targetModel}`]: [rec, ...existing],
          };
        }
        return prev;
      });
      // Set formData
      setFormData((prev) => ({ ...prev, [fieldName]: rec.id }));
      const fieldDef = fields.find((f) => f.name === fieldName);
      const displayField = fieldDef?.options?.display_field;
      const displayVal =
        displayField && rec.data[displayField] !== undefined
          ? rec.data[displayField]
          : rec.data.title || rec.data.name || rec.data.slug || `#${rec.id}`;
      setRelationSearchMsg((prev) => ({
        ...prev,
        [fieldName]: {
          type: 'success',
          text: `${t('explorer.bound_record') || '已绑定记录'}: #${rec.id} (${displayVal})`,
        },
      }));
    } catch {
      setRelationSearchMsg((prev) => ({
        ...prev,
        [fieldName]: {
          type: 'error',
          text: `${t('explorer.record_not_found') || '未找到 ID 为'} #${numId} ${t('explorer.of_record') || '的记录'}`,
        },
      }));
    } finally {
      setRelationSearchLoading((prev) => ({ ...prev, [fieldName]: false }));
    }
  };

  const handleDelete = async (id: number) => {
    if (!currentSystem?.slug || !selectedModel) return;
    if (!confirm(t('explorer.delete_confirm'))) return;
    try {
      await api.deleteRecord(currentSystem.slug, selectedModel.slug, id);
      loadRecords(currentSystem.slug, selectedModel, currentPage, currentPageSize);
    } catch (err: any) {
      alert(err.message || 'Delete failed');
    }
  };

  const handleSaveRecord = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!currentSystem?.slug || !selectedModel) return;
    try {
      // Filter payload strictly to active fields to ensure removed fields are deleted from record
      const payload: Record<string, any> = {};
      const sortVal =
        formData.sort !== '' && formData.sort !== undefined ? Number(formData.sort) : 255;
      payload.sort = Math.max(0, Math.min(255, Number.isNaN(sortVal) ? 255 : Math.floor(sortVal)));

      fields.forEach((f) => {
        if (formData[f.name] !== undefined && formData[f.name] !== '') {
          payload[f.name] = formData[f.name];
        } else if (f.field_type === 'boolean') {
          payload[f.name] = !!formData[f.name];
        } else if (formData[f.name] === '' && !f.is_required) {
          payload[f.name] = null;
        }
      });

      if (editingRecord) {
        await api.updateRecord(currentSystem.slug, selectedModel.slug, editingRecord.id, payload);
      } else {
        await api.createRecord(currentSystem.slug, selectedModel.slug, payload);
      }
      setIsRecordModalOpen(false);
      loadRecords(currentSystem.slug, selectedModel, currentPage, currentPageSize);
    } catch (err: any) {
      alert(err.message || 'Save failed');
    }
  };

  // If no subsystem is available
  if (!currentSystem) {
    return (
      <div className="space-y-6">
        <div className="flex items-center justify-between">
          <div>
            <h1 className="text-xl font-bold text-slate-900 dark:text-slate-100">
              {t('explorer.title')}
            </h1>
            <p className="mt-1 text-xs text-slate-500 dark:text-slate-400">{t('explorer.desc')}</p>
          </div>
          <Button disabled title={t('explorer.no_system_desc')}>
            <Plus className="h-4 w-4" />
            <span>{t('explorer.create_record')}</span>
          </Button>
        </div>

        <Card className="mx-auto max-w-2xl px-6 py-16 text-center">
          <div className="mx-auto mb-4 flex h-14 w-14 items-center justify-center rounded-2xl border border-amber-200 bg-amber-50 text-amber-600 dark:border-amber-800/60 dark:bg-amber-950/60 dark:text-amber-400">
            <AlertTriangle className="h-7 w-7" />
          </div>
          <h2 className="mb-2 text-lg font-bold text-slate-900 dark:text-slate-100">
            {t('explorer.no_system_title')}
          </h2>
          <p className="mx-auto mb-6 max-w-md text-sm text-slate-500 dark:text-slate-400">
            {t('explorer.no_system_desc')}
          </p>
          {onNavigate && (
            <Button onClick={() => onNavigate('systems')} className="gap-2">
              <Layers className="h-4 w-4" />
              <span>{t('explorer.go_to_systems')}</span>
            </Button>
          )}
        </Card>
      </div>
    );
  }

  // If subsystem exists, but has 0 models
  if (models.length === 0 && !loading) {
    return (
      <div className="space-y-6">
        <div className="flex items-center justify-between">
          <div>
            <div className="flex items-center gap-2">
              <h1 className="text-xl font-bold text-slate-900 dark:text-slate-100">
                {t('explorer.title')}
              </h1>
              <Badge variant="success">/{currentSystem.slug}</Badge>
            </div>
            <p className="mt-1 text-xs text-slate-500 dark:text-slate-400">{t('explorer.desc')}</p>
          </div>
          <Button disabled title={t('explorer.no_models_desc')}>
            <Plus className="h-4 w-4" />
            <span>{t('explorer.create_record')}</span>
          </Button>
        </div>

        <Card className="mx-auto max-w-2xl px-6 py-16 text-center">
          <div className="mx-auto mb-4 flex h-14 w-14 items-center justify-center rounded-2xl border border-sky-200 bg-sky-50 text-sky-600 dark:border-sky-800/60 dark:bg-sky-950/60 dark:text-sky-400">
            <Database className="h-7 w-7" />
          </div>
          <h2 className="mb-2 text-lg font-bold text-slate-900 dark:text-slate-100">
            {t('explorer.no_models_title')}
          </h2>
          <p className="mx-auto mb-6 max-w-md text-sm text-slate-500 dark:text-slate-400">
            {t('explorer.no_models_desc')}
          </p>
          {onNavigate && (
            <Button onClick={() => onNavigate('models')} className="gap-2">
              <Database className="h-4 w-4" />
              <span>{t('explorer.go_to_models')}</span>
            </Button>
          )}
        </Card>
      </div>
    );
  }

  return (
    <div className="space-y-6">
      <div className="flex flex-col justify-between gap-4 sm:flex-row sm:items-center">
        <div>
          <div className="flex items-center gap-2">
            <h1 className="text-xl font-bold text-slate-900 dark:text-slate-100">
              {t('explorer.title')}
            </h1>
            <Badge variant="success">/{currentSystem.slug}</Badge>
          </div>
          <p className="mt-1 text-xs text-slate-500 dark:text-slate-400">
            {t('explorer.desc')} ({total} records)
          </p>
        </div>

        {/* Model Dropdown Selector */}
        <div className="flex items-center gap-3">
          <select
            className="rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm text-slate-800 focus:border-emerald-500 focus:outline-none dark:border-slate-800 dark:bg-slate-900 dark:text-slate-200"
            value={selectedModel?.slug || ''}
            onChange={(e) => handleSelectModel(e.target.value)}
          >
            {models.map((m) => (
              <option key={m.id} value={m.slug}>
                {m.name} ({m.slug})
              </option>
            ))}
          </select>

          {selectedModel && (
            <Button onClick={openCreateModal} className="shrink-0 gap-1.5">
              <Plus className="h-4 w-4" />
              <span>{t('explorer.create_record')}</span>
            </Button>
          )}
        </div>
      </div>

      {/* Dynamic Data Table */}
      <Card className="overflow-hidden p-0">
        <div className="overflow-x-auto">
          <table className="w-full text-left text-sm text-slate-700 dark:text-slate-300">
            <thead className="border-b border-slate-200 bg-slate-50 text-xs font-medium uppercase text-slate-500 dark:border-slate-800 dark:bg-slate-950/60 dark:text-slate-400">
              <tr>
                <th className="w-16 px-5 py-3">ID</th>
                <th className="w-20 px-5 py-3">{t('explorer.sort')}</th>
                {fields.map((f) => (
                  <th key={f.id} className="px-5 py-3">
                    {f.label}{' '}
                    <span className="font-mono text-[10px] text-slate-400 dark:text-slate-500">
                      ({f.name})
                    </span>
                  </th>
                ))}
                <th className="px-5 py-3">{t('explorer.created_at')}</th>
                <th className="px-5 py-3">{t('explorer.updated_at')}</th>
                <th className="px-5 py-3 text-right">Actions</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-200 text-xs dark:divide-slate-800/60">
              {records.map((rec) => (
                <tr
                  key={rec.id}
                  className="transition hover:bg-slate-50 dark:hover:bg-slate-800/30"
                >
                  <td className="px-5 py-3 font-mono text-slate-400 dark:text-slate-500">
                    #{rec.id}
                  </td>
                  <td className="px-5 py-3">
                    <span className="inline-flex items-center rounded bg-slate-100 px-2 py-0.5 font-mono text-xs font-medium text-slate-700 dark:bg-slate-800 dark:text-slate-300">
                      {rec.sort ?? 255}
                    </span>
                  </td>
                  {fields.map((f) => {
                    const val = rec.data[f.name];
                    if (val === undefined || val === null || val === '') {
                      return (
                        <td
                          key={f.id}
                          className="max-w-xs truncate px-5 py-3 text-slate-400 dark:text-slate-500"
                        >
                          -
                        </td>
                      );
                    }

                    if (f.field_type === 'relation') {
                      const targetModel = f.options?.target_model;
                      const displayField = f.options?.display_field;
                      const targetRecord = relationRecords[targetModel]?.find(
                        (r) => r.id === Number(val),
                      );
                      let targetLabel: string | null = null;
                      if (targetRecord) {
                        if (displayField && targetRecord.data[displayField] !== undefined) {
                          targetLabel = String(targetRecord.data[displayField]);
                        } else {
                          targetLabel =
                            targetRecord.data.title ||
                            targetRecord.data.name ||
                            targetRecord.data.slug ||
                            `#${val}`;
                        }
                      }

                      return (
                        <td key={f.id} className="max-w-xs truncate px-5 py-3">
                          <span
                            className="inline-flex items-center gap-1 rounded bg-sky-50 px-2 py-0.5 font-mono text-xs font-semibold text-sky-700 dark:bg-sky-950/60 dark:text-sky-300"
                            title={targetModel ? `Relation to ${targetModel}` : undefined}
                          >
                            <LinkIcon className="h-3 w-3" />#{val}
                            {targetLabel && (
                              <span className="font-sans font-normal text-slate-500">
                                ({targetLabel.slice(0, 20)})
                              </span>
                            )}
                          </span>
                        </td>
                      );
                    }

                    const displayVal = typeof val === 'object' ? JSON.stringify(val) : String(val);
                    return (
                      <td
                        key={f.id}
                        className="max-w-xs truncate px-5 py-3 text-slate-800 dark:text-slate-200"
                      >
                        {displayVal}
                      </td>
                    );
                  })}
                  <td className="px-5 py-3 font-mono text-[11px] text-slate-500 dark:text-slate-400">
                    {new Date(rec.created_at).toLocaleString()}
                  </td>
                  <td className="px-5 py-3 font-mono text-[11px] text-slate-500 dark:text-slate-400">
                    {rec.updated_at ? new Date(rec.updated_at).toLocaleString() : '-'}
                  </td>
                  <td className="space-x-2 px-5 py-3 text-right">
                    <button
                      onClick={() => openEditModal(rec)}
                      className="rounded p-1 text-slate-400 transition hover:text-emerald-600 dark:hover:text-emerald-400"
                      title="Edit"
                    >
                      <Edit2 className="h-3.5 w-3.5" />
                    </button>
                    <button
                      onClick={() => handleDelete(rec.id)}
                      className="rounded p-1 text-slate-400 transition hover:text-rose-600 dark:hover:text-rose-400"
                      title="Delete"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </td>
                </tr>
              ))}
              {records.length === 0 && (
                <tr>
                  <td
                    colSpan={fields.length + 5}
                    className="py-12 text-center text-slate-500 dark:text-slate-400"
                  >
                    {loading ? t('common.loading') : t('explorer.no_records')}
                  </td>
                </tr>
              )}
            </tbody>
          </table>
        </div>

        {/* Reusable Pagination */}
        <Pagination
          page={currentPage}
          pageSize={currentPageSize}
          total={total}
          onPageChange={handlePageChange}
          onPageSizeChange={handlePageSizeChange}
          pageSizeOptions={[15, 30, 50]}
        />
      </Card>

      {/* Record Edit/Create Modal */}
      <Modal
        isOpen={isRecordModalOpen}
        onClose={() => setIsRecordModalOpen(false)}
        title={editingRecord ? t('explorer.edit_record') : t('explorer.create_record')}
      >
        <form onSubmit={handleSaveRecord} className="space-y-4">
          <div>
            <label className="mb-1 block text-xs font-medium text-slate-700 dark:text-slate-300">
              {t('explorer.sort')}{' '}
              <span className="font-mono text-slate-400 dark:text-slate-500">(sort)</span>
            </label>
            <Input
              type="number"
              min={0}
              max={255}
              value={formData.sort !== undefined ? formData.sort : 255}
              onChange={(e) =>
                setFormData({
                  ...formData,
                  sort:
                    e.target.value === '' ? '' : Math.max(0, Math.min(255, Number(e.target.value))),
                })
              }
            />
            <p className="mt-1 text-[11px] text-slate-400 dark:text-slate-500">
              {t('explorer.sort_help')}
            </p>
          </div>

          {fields.map((f) => (
            <div key={f.id}>
              <label className="mb-1 block text-xs font-medium text-slate-700 dark:text-slate-300">
                {f.label}{' '}
                <span className="font-mono text-slate-400 dark:text-slate-500">({f.name})</span>
                {f.is_required && <span className="ml-1 text-rose-600 dark:text-rose-400">*</span>}
              </label>

              {f.field_type === 'boolean' ? (
                <div className="flex items-center gap-2">
                  <input
                    type="checkbox"
                    checked={!!formData[f.name]}
                    onChange={(e) => setFormData({ ...formData, [f.name]: e.target.checked })}
                    className="rounded border-slate-300 bg-white text-emerald-600 focus:ring-emerald-500 dark:border-slate-800 dark:bg-slate-950"
                  />
                  <span className="text-xs text-slate-700 dark:text-slate-300">
                    {formData[f.name] ? 'True / Yes' : 'False / No'}
                  </span>
                </div>
              ) : f.field_type === 'richtext' ? (
                <textarea
                  rows={3}
                  className="w-full rounded-lg border border-slate-300 bg-white px-3.5 py-2 text-sm text-slate-900 placeholder-slate-400 focus:border-emerald-500 focus:outline-none focus:ring-1 focus:ring-emerald-500 dark:border-slate-800 dark:bg-slate-950 dark:text-slate-100 dark:placeholder-slate-500"
                  value={formData[f.name] || ''}
                  onChange={(e) => setFormData({ ...formData, [f.name]: e.target.value })}
                />
              ) : f.field_type === 'relation' && f.options?.target_model ? (
                <div className="space-y-2">
                  <select
                    required={f.is_required}
                    className="w-full rounded-lg border border-slate-300 bg-white px-3.5 py-2 text-sm text-slate-900 focus:border-emerald-500 focus:outline-none dark:border-slate-800 dark:bg-slate-950 dark:text-slate-100"
                    value={
                      formData[f.name] !== undefined && formData[f.name] !== null
                        ? String(formData[f.name])
                        : ''
                    }
                    onChange={(e) =>
                      setFormData({
                        ...formData,
                        [f.name]: e.target.value ? Number(e.target.value) : '',
                      })
                    }
                  >
                    <option value="">{t('explorer.select_relation_record')}</option>
                    {(relationRecords[f.options.target_model] || []).map((relRec) => {
                      const displayField = f.options?.display_field;
                      const displayVal =
                        displayField && relRec.data[displayField] !== undefined
                          ? relRec.data[displayField]
                          : relRec.data.title ||
                            relRec.data.name ||
                            relRec.data.slug ||
                            Object.values(relRec.data)[0] ||
                            `Record #${relRec.id}`;
                      return (
                        <option key={relRec.id} value={relRec.id}>
                          #{relRec.id} - {String(displayVal).slice(0, 45)}
                        </option>
                      );
                    })}
                  </select>

                  {/* Search history record by ID */}
                  <div className="flex items-center gap-2">
                    <div className="relative flex-1">
                      <input
                        type="number"
                        placeholder={
                          t('explorer.search_by_id_placeholder') || '输入历史记录 ID 搜索绑定...'
                        }
                        className="w-full rounded-lg border border-slate-200 bg-slate-50/50 px-3 py-1.5 text-xs text-slate-900 placeholder-slate-400 focus:border-emerald-500 focus:bg-white focus:outline-none dark:border-slate-800 dark:bg-slate-900 dark:text-slate-100 dark:placeholder-slate-500"
                        value={relationSearchId[f.name] || ''}
                        onChange={(e) =>
                          setRelationSearchId({ ...relationSearchId, [f.name]: e.target.value })
                        }
                        onKeyDown={(e) => {
                          if (e.key === 'Enter') {
                            e.preventDefault();
                            handleSearchRelationRecord(
                              f.name,
                              f.options.target_model,
                              f.options.target_system,
                            );
                          }
                        }}
                      />
                    </div>
                    <Button
                      type="button"
                      size="sm"
                      variant="secondary"
                      disabled={relationSearchLoading[f.name] || !relationSearchId[f.name]}
                      onClick={() =>
                        handleSearchRelationRecord(
                          f.name,
                          f.options.target_model,
                          f.options.target_system,
                        )
                      }
                      className="gap-1 whitespace-nowrap text-xs"
                    >
                      <Search className="h-3 w-3" />
                      <span>
                        {relationSearchLoading[f.name] ? t('common.loading') : t('common.search')}
                      </span>
                    </Button>
                  </div>

                  {relationSearchMsg[f.name] && (
                    <p
                      className={`text-[11px] ${
                        relationSearchMsg[f.name]?.type === 'success'
                          ? 'text-emerald-600 dark:text-emerald-400'
                          : 'text-rose-500 dark:text-rose-400'
                      }`}
                    >
                      {relationSearchMsg[f.name]?.text}
                    </p>
                  )}

                  <p className="font-mono text-[11px] text-sky-600 dark:text-sky-400">
                    Target model:{' '}
                    {f.options.target_system && f.options.target_system !== currentSystem?.slug
                      ? `${f.options.target_system}/${f.options.target_model}`
                      : f.options.target_model}
                    {f.options.display_field && ` (Display: ${f.options.display_field})`} • Default
                    top 10
                  </p>
                </div>
              ) : (
                <Input
                  required={f.is_required}
                  type={
                    f.field_type === 'integer' ||
                    f.field_type === 'number' ||
                    f.field_type === 'relation'
                      ? 'number'
                      : 'text'
                  }
                  value={formData[f.name] !== undefined ? formData[f.name] : ''}
                  onChange={(e) =>
                    setFormData({
                      ...formData,
                      [f.name]:
                        f.field_type === 'integer' ||
                        f.field_type === 'number' ||
                        f.field_type === 'relation'
                          ? e.target.value === ''
                            ? ''
                            : Number(e.target.value)
                          : e.target.value,
                    })
                  }
                />
              )}
            </div>
          ))}

          <div className="flex justify-end gap-2 pt-2">
            <Button type="button" variant="ghost" onClick={() => setIsRecordModalOpen(false)}>
              {t('common.cancel')}
            </Button>
            <Button type="submit">{t('common.save')}</Button>
          </div>
        </form>
      </Modal>
    </div>
  );
}
