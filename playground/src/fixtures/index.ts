// Fixture definitions for the playground

export interface Fixture {
  name: string;
  description: string;
  content: unknown;
}

// Simple linear flow: Input -> Submit -> Done
const simpleLinear: Fixture = {
  name: 'Simple Linear',
  description: 'Basic single-view flow with input and submit',
  content: {
    id: 'simple-linear',
    data: { name: '' },
    navigation: {
      BEGIN: 'FLOW_1',
      FLOW_1: {
        startState: 'VIEW_Input',
        VIEW_Input: {
          state_type: 'VIEW',
          ref: 'input-view',
          transitions: { submit: 'END_Done' },
        },
        END_Done: {
          state_type: 'END',
          outcome: 'completed',
        },
      },
    },
    views: [
      {
        id: 'input-view',
        type: 'collection',
        values: [
          { type: 'text', value: 'Welcome! Please enter your name.' },
          { type: 'input', binding: 'name', label: 'Your Name', placeholder: 'Enter your name' },
          { type: 'action', value: 'submit', label: 'Submit' },
        ],
      },
    ],
  },
};

// Multi-view wizard
const multiViewWizard: Fixture = {
  name: 'Multi-View Wizard',
  description: '3-step wizard with prev/next navigation',
  content: {
    id: 'wizard',
    data: { firstName: '', lastName: '', email: '' },
    navigation: {
      BEGIN: 'FLOW_1',
      FLOW_1: {
        startState: 'VIEW_Step1',
        VIEW_Step1: {
          state_type: 'VIEW',
          ref: 'step1-view',
          transitions: { next: 'VIEW_Step2' },
        },
        VIEW_Step2: {
          state_type: 'VIEW',
          ref: 'step2-view',
          transitions: { prev: 'VIEW_Step1', next: 'VIEW_Step3' },
        },
        VIEW_Step3: {
          state_type: 'VIEW',
          ref: 'step3-view',
          transitions: { prev: 'VIEW_Step2', submit: 'END_Done' },
        },
        END_Done: { state_type: 'END', outcome: 'completed' },
      },
    },
    views: [
      {
        id: 'step1-view',
        type: 'collection',
        values: [
          { type: 'info', title: 'Step 1 of 3', text: 'Enter your first name' },
          { type: 'input', binding: 'firstName', label: 'First Name' },
          { type: 'action', value: 'next', label: 'Next' },
        ],
      },
      {
        id: 'step2-view',
        type: 'collection',
        values: [
          { type: 'info', title: 'Step 2 of 3', text: 'Enter your last name' },
          { type: 'input', binding: 'lastName', label: 'Last Name' },
          {
            type: 'collection',
            values: [
              { type: 'action', value: 'prev', label: 'Back' },
              { type: 'action', value: 'next', label: 'Next' },
            ],
          },
        ],
      },
      {
        id: 'step3-view',
        type: 'collection',
        values: [
          { type: 'info', title: 'Step 3 of 3', text: 'Enter your email' },
          { type: 'input', binding: 'email', label: 'Email', inputType: 'email' },
          {
            type: 'collection',
            values: [
              { type: 'action', value: 'prev', label: 'Back' },
              { type: 'action', value: 'submit', label: 'Complete' },
            ],
          },
        ],
      },
    ],
  },
};

// Validation form
const validationForm: Fixture = {
  name: 'Validation Form',
  description: 'Form with multiple validators',
  content: {
    id: 'validation-form',
    data: { email: '', username: '', age: null },
    navigation: {
      BEGIN: 'FLOW_1',
      FLOW_1: {
        startState: 'VIEW_Form',
        VIEW_Form: {
          state_type: 'VIEW',
          ref: 'form-view',
          transitions: { submit: 'END_Done' },
        },
        END_Done: { state_type: 'END', outcome: 'submitted' },
      },
    },
    views: [
      {
        id: 'form-view',
        type: 'collection',
        values: [
          { type: 'info', title: 'Registration Form', text: 'Fill out all fields to continue' },
          { type: 'input', binding: 'email', label: 'Email', inputType: 'email' },
          { type: 'input', binding: 'username', label: 'Username' },
          { type: 'input', binding: 'age', label: 'Age', inputType: 'number' },
          { type: 'action', value: 'submit', label: 'Register' },
        ],
      },
    ],
    schema: {
      ROOT: {
        email: {
          type: 'StringType',
          validation: [
            { type: 'required', message: 'Email is required' },
            { type: 'email', message: 'Please enter a valid email' },
          ],
        },
        username: {
          type: 'StringType',
          validation: [
            { type: 'required', message: 'Username is required' },
            {
              type: 'minLength',
              options: { value: 3 },
              message: 'Username must be at least 3 characters',
            },
            {
              type: 'pattern',
              options: { pattern: '^[a-zA-Z0-9_]+$' },
              message: 'Username can only contain letters, numbers, and underscores',
            },
          ],
        },
        age: {
          type: 'IntegerType',
          validation: [
            { type: 'required', message: 'Age is required' },
            { type: 'min', options: { value: 18 }, message: 'You must be at least 18 years old' },
          ],
        },
      },
    },
  },
};

// Conditional flow
const conditionalFlow: Fixture = {
  name: 'Conditional Flow',
  description: 'ACTION state that branches based on age',
  content: {
    id: 'conditional',
    data: { age: 0 },
    navigation: {
      BEGIN: 'FLOW_1',
      FLOW_1: {
        startState: 'VIEW_AgeInput',
        VIEW_AgeInput: {
          state_type: 'VIEW',
          ref: 'age-view',
          transitions: { submit: 'ACTION_CheckAge' },
        },
        ACTION_CheckAge: {
          state_type: 'ACTION',
          exp: '@[{{age}} >= 18]@',
          transitions: {
            true: 'VIEW_Adult',
            false: 'VIEW_Minor',
          },
        },
        VIEW_Adult: {
          state_type: 'VIEW',
          ref: 'adult-view',
          transitions: { done: 'END_Done' },
        },
        VIEW_Minor: {
          state_type: 'VIEW',
          ref: 'minor-view',
          transitions: { done: 'END_Done' },
        },
        END_Done: { state_type: 'END', outcome: 'completed' },
      },
    },
    views: [
      {
        id: 'age-view',
        type: 'collection',
        values: [
          { type: 'info', title: 'Age Verification', text: 'Enter your age to continue' },
          { type: 'input', binding: 'age', label: 'Age', inputType: 'number' },
          { type: 'action', value: 'submit', label: 'Verify' },
        ],
      },
      {
        id: 'adult-view',
        type: 'collection',
        values: [
          { type: 'info', title: 'Welcome!', text: 'You are verified as an adult.' },
          { type: 'action', value: 'done', label: 'Continue' },
        ],
      },
      {
        id: 'minor-view',
        type: 'collection',
        values: [
          { type: 'info', title: 'Sorry', text: 'You must be 18 or older to continue.' },
          { type: 'action', value: 'done', label: 'Exit' },
        ],
      },
    ],
  },
};

// Template list
const templateList: Fixture = {
  name: 'Template List',
  description: 'Dynamic list with template expansion',
  content: {
    id: 'template-list',
    data: {
      items: [
        { id: '1', name: 'Apple', price: 1.5 },
        { id: '2', name: 'Banana', price: 0.75 },
        { id: '3', name: 'Orange', price: 2.0 },
      ],
    },
    navigation: {
      BEGIN: 'FLOW_1',
      FLOW_1: {
        startState: 'VIEW_List',
        VIEW_List: {
          state_type: 'VIEW',
          ref: 'list-view',
          transitions: { done: 'END_Done' },
        },
        END_Done: { state_type: 'END', outcome: 'completed' },
      },
    },
    views: [
      {
        id: 'list-view',
        type: 'collection',
        values: [
          { type: 'info', title: 'Product List', text: 'Available items:' },
          { type: 'text', value: 'Item 1: {{items[0].name}} - ${{items[0].price}}' },
          { type: 'text', value: 'Item 2: {{items[1].name}} - ${{items[1].price}}' },
          { type: 'text', value: 'Item 3: {{items[2].name}} - ${{items[2].price}}' },
          { type: 'action', value: 'done', label: 'Done' },
        ],
      },
    ],
  },
};

// All fixtures
export const fixtures: Fixture[] = [
  simpleLinear,
  multiViewWizard,
  validationForm,
  conditionalFlow,
  templateList,
];
