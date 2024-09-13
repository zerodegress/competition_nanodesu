
"use strict";

let PubAnnotationsData = require('./PubAnnotationsData.js')
let YAMLImport = require('./YAMLImport.js')
let GetAnnotations = require('./GetAnnotations.js')
let ListMaps = require('./ListMaps.js')
let SaveAnnotationsData = require('./SaveAnnotationsData.js')
let SaveMap = require('./SaveMap.js')
let RenameMap = require('./RenameMap.js')
let DeleteMap = require('./DeleteMap.js')
let ResetDatabase = require('./ResetDatabase.js')
let PublishMap = require('./PublishMap.js')
let DeleteAnnotations = require('./DeleteAnnotations.js')
let ListWorlds = require('./ListWorlds.js')
let GetAnnotationsData = require('./GetAnnotationsData.js')
let YAMLExport = require('./YAMLExport.js')
let SetKeyword = require('./SetKeyword.js')
let EditAnnotationsData = require('./EditAnnotationsData.js')
let SetRelationship = require('./SetRelationship.js')

module.exports = {
  PubAnnotationsData: PubAnnotationsData,
  YAMLImport: YAMLImport,
  GetAnnotations: GetAnnotations,
  ListMaps: ListMaps,
  SaveAnnotationsData: SaveAnnotationsData,
  SaveMap: SaveMap,
  RenameMap: RenameMap,
  DeleteMap: DeleteMap,
  ResetDatabase: ResetDatabase,
  PublishMap: PublishMap,
  DeleteAnnotations: DeleteAnnotations,
  ListWorlds: ListWorlds,
  GetAnnotationsData: GetAnnotationsData,
  YAMLExport: YAMLExport,
  SetKeyword: SetKeyword,
  EditAnnotationsData: EditAnnotationsData,
  SetRelationship: SetRelationship,
};
