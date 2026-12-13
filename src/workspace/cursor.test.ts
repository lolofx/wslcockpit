import test from 'node:test'
import assert from 'node:assert/strict'
import { isBlinkModeOnly } from './cursor.ts'

test('mode 12 seul est ignoré', () => assert.equal(isBlinkModeOnly([12]), true))
test('autres modes laissés à xterm', () => {
  assert.equal(isBlinkModeOnly([25]), false)
  assert.equal(isBlinkModeOnly([12, 25]), false)
  assert.equal(isBlinkModeOnly([]), false)
})
