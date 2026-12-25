// Shared only by the bootstrap closure. Never register these as a require-able module.
const primordials = (() => {
  const uncurry = method => Function.prototype.call.bind(method);
  return Object.freeze({
    __proto__: null,
    Map, Set, Date, RegExp, DataView, Error,
    ArrayIsArray: Array.isArray,
    ArrayBufferIsView: ArrayBuffer.isView,
    ObjectIs: Object.is,
    ObjectKeys: Object.keys,
    ObjectGetPrototypeOf: Object.getPrototypeOf,
    ObjectHasOwn: uncurry(Object.prototype.hasOwnProperty),
    PropertyIsEnumerable: uncurry(Object.prototype.propertyIsEnumerable),
    DateGetTime: uncurry(Date.prototype.getTime),
    MapGet: uncurry(Map.prototype.get),
    MapSet: uncurry(Map.prototype.set),
    MapHas: uncurry(Map.prototype.has),
    SetHas: uncurry(Set.prototype.has),
    SymbolToString: uncurry(Symbol.prototype.toString),
  });
})();
